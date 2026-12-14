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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_6e06760f5c25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l9 = l10;
    l11 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l7)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l12, 32u32)?;
            'blk_4: {
                if ops::i64_le_u(s_i64_0, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l12, 32u32)?;
            'blk_5: {
                if ops::i64_eq(s_i64_0, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l11, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, l3, l4, host)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l15 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                    l17 = l16;
                                    s_i32_0 = ops::i32_load(vm, 0, l14, 24u32)?;
                                    l18 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store8(vm, 0, l19, 0u32, l15)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                                    ops::i32_store(vm, 0, l19, 8u32, l18)?;
                                    l20 = l19;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l20);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l21 = s_i32_0;
                            l22 = l9;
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
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, l21, host)?;
                                        'blk_11: {
                                            if s_i32_0 != 0 {
                                                l27 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l28 = s_i32_0;
                                                ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                                ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                                l29 = l28;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l30 = s_i32_0;
                                                ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                                ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                                                l31 = s_i32_1;
                                                ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                                                ops::i32_store(vm, 0, l31, 4u32, 15i32)?;
                                                ops::i32_store(vm, 0, l31, 8u32, 15i32)?;
                                                ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                                                ops::i64_store(vm, 0, l31, 16u32, 8386093285582599492i64)?;
                                                ops::i32_store8(vm, 0, l31, 24u32, 101i32)?;
                                                ops::i32_store8(vm, 0, l31, 25u32, 32i32)?;
                                                ops::i32_store8(vm, 0, l31, 26u32, 110i32)?;
                                                ops::i32_store8(vm, 0, l31, 27u32, 101i32)?;
                                                ops::i32_store8(vm, 0, l31, 28u32, 115i32)?;
                                                ops::i32_store8(vm, 0, l31, 29u32, 116i32)?;
                                                ops::i32_store8(vm, 0, l31, 30u32, 101i32)?;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                                                l32 = s_i32_2;
                                                ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                                ops::i32_store(vm, 0, l32, 4u32, 15i32)?;
                                                ops::i32_store(vm, 0, l32, 8u32, 15i32)?;
                                                ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                                ops::i64_store(vm, 0, l32, 16u32, 7956018264456437860i64)?;
                                                ops::i32_store8(vm, 0, l32, 24u32, 101i32)?;
                                                ops::i32_store8(vm, 0, l32, 25u32, 32i32)?;
                                                ops::i32_store8(vm, 0, l32, 26u32, 110i32)?;
                                                ops::i32_store8(vm, 0, l32, 27u32, 97i32)?;
                                                ops::i32_store8(vm, 0, l32, 28u32, 109i32)?;
                                                ops::i32_store8(vm, 0, l32, 29u32, 101i32)?;
                                                ops::i32_store8(vm, 0, l32, 30u32, 32i32)?;
                                                s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                                                l33 = s_i32_3;
                                                ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                                ops::i32_store(vm, 0, l33, 4u32, 1i32)?;
                                                ops::i32_store(vm, 0, l33, 8u32, 1i32)?;
                                                ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                                ops::i32_store8(vm, 0, l33, 16u32, 39i32)?;
                                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l32, l33, host)?;
                                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l31, s_i32_2, host)?;
                                                l34 = s_i32_1;
                                                l35 = l21;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                                                l36 = s_i32_1;
                                                ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                                                ops::i32_store(vm, 0, l36, 4u32, 9i32)?;
                                                ops::i32_store(vm, 0, l36, 8u32, 9i32)?;
                                                ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                                                ops::i64_store(vm, 0, l36, 16u32, 7306080439996325927i64)?;
                                                ops::i32_store8(vm, 0, l36, 24u32, 32i32)?;
                                                l37 = l36;
                                                l38 = l5;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                                                l39 = s_i32_1;
                                                ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                                ops::i32_store(vm, 0, l39, 4u32, 4i32)?;
                                                ops::i32_store(vm, 0, l39, 8u32, 4i32)?;
                                                ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                                ops::i32_store(vm, 0, l39, 16u32, l34)?;
                                                ops::i32_store(vm, 0, l39, 20u32, l35)?;
                                                ops::i32_store(vm, 0, l39, 24u32, l37)?;
                                                ops::i32_store(vm, 0, l39, 28u32, l38)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l30, l39, host)?;
                                                l40 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l41 = s_i32_0;
                                                ops::i32_store8(vm, 0, l41, 0u32, l27)?;
                                                ops::i32_store(vm, 0, l41, 4u32, l29)?;
                                                ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                                l42 = l41;
                                                vm.set_mapped_i32(g_map, 0usize, l6)?;
                                                return Ok(l42);
                                            } else {
                                            }
                                        }
                                    }
                                    l25 = ops::i32_add(l25, 1i32);
                                    continue 'blk_9;
                                    break 'blk_9;
                                }
                            }
                            l43 = l21;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l44 = s_i32_1;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l44, 16u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l9, l44, host)?;
                            l9 = s_i32_0;
                            l45 = l21;
                            s_i64_1 = ops::i64_load(vm, 0, l14, 8u32)?;
                            l46 = s_i64_1;
                            l47 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l48 = s_i32_1;
                            ops::i32_store(vm, 0, l48, 0u32, l45)?;
                            ops::i64_store(vm, 0, l48, 8u32, l46)?;
                            ops::i32_store8(vm, 0, l48, 16u32, l47)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l8, l48, host)?;
                            s_i64_1 = ops::i64_load(vm, 0, l14, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 13usize, l0, s_i64_1, l3, l4, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l50 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l51 = s_i32_0;
                                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                    l52 = l51;
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 16u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store8(vm, 0, l54, 0u32, l50)?;
                                    ops::i32_store(vm, 0, l54, 4u32, l52)?;
                                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                                    l55 = l54;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l55);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l49, 8u32)?;
                            l11 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                            l56 = s_i32_1;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l56, 16u32, 118i32)?;
                            ops::i32_store8(vm, 0, l56, 17u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l56, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l0, l11, l4, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l57 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l58 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            l59 = l58;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l61 = s_i32_1;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l61, 16u32, 8223683306486719822i64)?;
                            ops::i64_store(vm, 0, l61, 24u32, 7214878127937582447i64)?;
                            ops::i64_store(vm, 0, l61, 32u32, 7598805615169528677i64)?;
                            ops::i32_store8(vm, 0, l61, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l61, 41u32, 110i32)?;
                            ops::i32_store8(vm, 0, l61, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l61, 43u32, 39i32)?;
                            l62 = l61;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            l63 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                            l64 = s_i32_1;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l64, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l64, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l64, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l64, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l64, 20u32, 32i32)?;
                            l65 = l64;
                            s_i64_1 = ops::i64_load(vm, 0, l12, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l12, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, s_i64_1, s_i64_2, host)?;
                            l66 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l67 = s_i32_1;
                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                            ops::i32_store(vm, 0, l67, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l67, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l67, 16u32, 7305437230073736480i64)?;
                            ops::i64_store(vm, 0, l67, 24u32, 7311709883545579552i64)?;
                            ops::i32_store8(vm, 0, l67, 32u32, 100i32)?;
                            ops::i32_store8(vm, 0, l67, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l67, 34u32, 119i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l68 = s_i32_2;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l68, 16u32, 7957688086285546601i64)?;
                            ops::i64_store(vm, 0, l68, 24u32, 7598538394094236787i64)?;
                            ops::i32_store8(vm, 0, l68, 32u32, 100i32)?;
                            ops::i32_store8(vm, 0, l68, 33u32, 101i32)?;
                            ops::i32_store8(vm, 0, l68, 34u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l67, l68, host)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l69 = s_i32_2;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l69, 16u32, 2336070161932623969i64)?;
                            ops::i64_store(vm, 0, l69, 24u32, 2819364917393651496i64)?;
                            ops::i32_store8(vm, 0, l69, 32u32, 99i32)?;
                            ops::i32_store8(vm, 0, l69, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l69, 34u32, 110i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                            l70 = s_i32_3;
                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                            ops::i32_store(vm, 0, l70, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l70, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l70, 16u32, 115i32)?;
                            ops::i32_store8(vm, 0, l70, 17u32, 116i32)?;
                            ops::i32_store8(vm, 0, l70, 18u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l69, l70, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_1, s_i32_2, host)?;
                            l71 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            l72 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                            l73 = s_i32_1;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l73, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l73, 16u32, 32i32)?;
                            ops::i32_store8(vm, 0, l73, 17u32, 46i32)?;
                            ops::i32_store8(vm, 0, l73, 18u32, 46i32)?;
                            ops::i32_store8(vm, 0, l73, 19u32, 46i32)?;
                            ops::i32_store8(vm, 0, l73, 20u32, 39i32)?;
                            ops::i32_store8(vm, 0, l73, 21u32, 41i32)?;
                            l74 = l73;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l75 = s_i32_1;
                            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                            ops::i32_store(vm, 0, l75, 4u32, 7i32)?;
                            ops::i32_store(vm, 0, l75, 8u32, 7i32)?;
                            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l75, 16u32, l62)?;
                            ops::i32_store(vm, 0, l75, 20u32, l63)?;
                            ops::i32_store(vm, 0, l75, 24u32, l65)?;
                            ops::i32_store(vm, 0, l75, 28u32, l66)?;
                            ops::i32_store(vm, 0, l75, 32u32, l71)?;
                            ops::i32_store(vm, 0, l75, 36u32, l72)?;
                            ops::i32_store(vm, 0, l75, 40u32, l74)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l60, l75, host)?;
                            l76 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l57)?;
                            ops::i32_store(vm, 0, l77, 4u32, l59)?;
                            ops::i32_store(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l78);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
            l11 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l79 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l8, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l83 = s_i32_0;
    ops::i32_store8(vm, 0, l83, 0u32, l79)?;
    ops::i32_store(vm, 0, l83, 4u32, l80)?;
    ops::i32_store(vm, 0, l83, 8u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_9404148706de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l4 = s_i32_0;
            l5 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l7) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 4i32)), 0u32)?;
                    l9 = s_i32_0;
                    'blk_5: {
                        s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l10 = 1i32;
                                s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                                l11 = s_i64_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l9, 16u32)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l9, 17u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l14 = s_i32_0;
                                ops::i32_store8(vm, 0, l14, 0u32, l10)?;
                                ops::i64_store(vm, 0, l14, 8u32, l11)?;
                                ops::i32_store8(vm, 0, l14, 16u32, l12)?;
                                ops::i32_store8(vm, 0, l14, 17u32, l13)?;
                                l15 = l14;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l15);
                            } else {
                            }
                        }
                    }
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = 0i32;
    l17 = 0i64;
    l18 = 0i32;
    l19 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l20 = s_i32_0;
    ops::i32_store8(vm, 0, l20, 0u32, l16)?;
    ops::i64_store(vm, 0, l20, 8u32, l17)?;
    ops::i32_store8(vm, 0, l20, 16u32, l18)?;
    ops::i32_store8(vm, 0, l20, 17u32, l19)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_aa02c3df3ec3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 1u32, l6)?;
            ops::i32_store8(vm, 0, l8, 2u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l9);
        } else {
        }
    }
    l10 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
            l14 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l2, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l15 = 1i32;
                        l16 = 1i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l14, 8u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                        l18 = s_i32_0;
                        ops::i32_store8(vm, 0, l18, 0u32, l15)?;
                        ops::i32_store8(vm, 0, l18, 1u32, l16)?;
                        ops::i32_store8(vm, 0, l18, 2u32, l17)?;
                        l19 = l18;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l19);
                    } else {
                    }
                }
            }
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l20 = 1i32;
    l21 = 0i32;
    l22 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
    ops::i32_store8(vm, 0, l23, 1u32, l21)?;
    ops::i32_store8(vm, 0, l23, 2u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_826038d09e1e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l4) != 0 {
            l7 = l0;
            l8 = l1;
            l9 = l2;
            l10 = l3;
            l11 = l5;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            let __t0 = l7;
            let __t1 = l8;
            let __t2 = l9;
            let __t3 = l10;
            let __t4 = l11;
            return dispatch.tail_step_p_i32_i64_i64_i64_i64_ret_i32(c_map, 1usize, __t0, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_gt_u(l3, 0i64) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, 1i64, host)?;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l12 = s_i64_0;
    'blk_3: {
        if ops::i64_ge_u(l5, l12) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l16 = l15;
    l17 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 32i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l18, 19u32, 32i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 18i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 18i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l21, 16u32, 8319383698989933856i64)?;
    ops::i64_store(vm, 0, l21, 24u32, 8314037902178017568i64)?;
    ops::i32_store8(vm, 0, l21, 32u32, 116i32)?;
    ops::i32_store8(vm, 0, l21, 33u32, 32i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l12, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 20i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 20i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l24, 16u32, 7954884667833999648i64)?;
    ops::i64_store(vm, 0, l24, 24u32, 8027138759880550516i64)?;
    ops::i32_store8(vm, 0, l24, 32u32, 117i32)?;
    ops::i32_store8(vm, 0, l24, 33u32, 110i32)?;
    ops::i32_store8(vm, 0, l24, 34u32, 100i32)?;
    ops::i32_store8(vm, 0, l24, 35u32, 32i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l5, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 16u32, l17)?;
    ops::i32_store(vm, 0, l27, 20u32, l19)?;
    ops::i32_store(vm, 0, l27, 24u32, l20)?;
    ops::i32_store(vm, 0, l27, 28u32, l22)?;
    ops::i32_store(vm, 0, l27, 32u32, l23)?;
    ops::i32_store(vm, 0, l27, 36u32, l25)?;
    ops::i32_store(vm, 0, l27, 40u32, l26)?;
    l28 = l27;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    let __t5 = l16;
    let __t6 = l28;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 6usize, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_826038d09e1e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_826038d09e1e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1f76406db125(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l6 = s_i32_1;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l6, 16u32, 112i32)?;
            ops::i32_store8(vm, 0, l6, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l6, 18u32, 98i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l6, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
    l8 = s_i64_0;
    'blk_4: {
        if ops::i64_lt_u(l8, l3) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l10, 16u32, 100i32)?;
                    ops::i32_store8(vm, 0, l10, 17u32, 99i32)?;
                    ops::i32_store8(vm, 0, l10, 18u32, 47i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l10, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                            l12 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, 47i32, host)?;
                            l13 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                                    l14 = s_i32_1;
                                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                                    ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l14, 16u32, 58i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l14, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l8, 1i64, host)?;
                                    l8 = s_i64_0;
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
    l15 = l8;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_977e668d285c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l7 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = l2;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            l11 = s_i32_1;
            l12 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l13, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l14 = s_i64_0;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 1i32, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l17 = s_i64_0;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    'blk_5: {
                        if ops::i64_lt_u(l17, l5) != 0 {
                            s_i32_0 = ops::i64_gt_u(l16, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l16, 1i64, host)?;
                            l16 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
                                    l19 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l16, 1i64, host)?;
                                            l16 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l17, 1i64, host)?;
                    l17 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            'blk_9: {
                if ops::i64_lt_u(l17, l5) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l17, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l17, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                    l20 = s_i32_1;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l20, 16u32, 47i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l20, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l22 = l2;
                            s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                            l23 = s_i32_1;
                            l24 = 1i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l25 = s_i32_1;
                            ops::i32_store(vm, 0, l25, 0u32, l22)?;
                            ops::i32_store(vm, 0, l25, 4u32, l23)?;
                            ops::i32_store8(vm, 0, l25, 8u32, l24)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l25, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l17, 1i64, host)?;
                            l26 = s_i64_0;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l26);
                        } else {
                        }
                    }
                } else {
                }
            }
            l27 = l17;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    'blk_12: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l7, 47i32, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                    l29 = ops::i64_extend_i32_u(s_i32_0);
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_gt_u(l29, 0i64)) != 0 {
                                break 'blk_14;
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l29, 1i64, host)?;
                            l29 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l7, l29, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 47i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l30 = l2;
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l29, 1i64, host)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l7, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l7, s_i64_2, ops::i64_extend_i32_u(s_i32_3), host)?;
                                    l31 = s_i32_1;
                                    l32 = 1i32;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l33 = s_i32_1;
                                    ops::i32_store(vm, 0, l33, 0u32, l30)?;
                                    ops::i32_store(vm, 0, l33, 4u32, l31)?;
                                    ops::i32_store8(vm, 0, l33, 8u32, l32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l33, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
                                    l34 = s_i64_0;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l34);
                                } else {
                                }
                            }
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    s_i32_0 = l35;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    s_i32_0 = l36;
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            s_i32_0 = l37;
        }
    }
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
    l39 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l39, 0i64, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 1i64, s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, s_i64_1, host)?;
    l40 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_7c458e758b61(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    l7 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l7, l6) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_4: {
        if ops::i64_lt_u(l7, l6) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, l2);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l8 = s_i32_0;
    'blk_5: {
        if l8 != 0 {
            'blk_6: {
                if ops::i64_lt_u(l7, l6) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            'blk_8: {
                if ops::i64_lt_u(l7, l6) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                } else {
                }
            }
            l9 = l7;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l9);
        } else {
        }
    }
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l6)) != 0 {
                break 'blk_10;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l10 = s_i32_0;
            'blk_12: {
                if l8 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
                            l7 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
                                    l11 = s_i64_0;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l11);
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 4usize, l0, l7, l3, l4, host)?;
                                            l7 = s_i64_0;
                                        } else {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
                                            l7 = s_i64_0;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l10, 32u32)?;
                    'blk_16: {
                        if ops::i64_le_u(s_i64_0, 1i64) != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
                            l7 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 4usize, l0, l7, l3, l4, host)?;
                                    l7 = s_i64_0;
                                } else {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
                                    l7 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l12 = l7;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_0e97d0e2cbf9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l6 = s_i32_0;
    l7 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l8, 32u32)?;
                    'blk_4: {
                        if ops::i64_ne(s_i64_0, 1i64) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                        }
                    }
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l7, host)?;
            l9 = s_i64_0;
            'blk_6: {
                if ops::i64_ge_u(l9, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l9, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l11 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l9, 1i64, host)?;
            l12 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 22i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 117i32)?;
            ops::i32_store8(vm, 0, l13, 20u32, 99i32)?;
            ops::i32_store8(vm, 0, l13, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l13, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    'blk_9: {
                        if ops::i64_lt_u(l12, l3) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 17i32, host)?;
                    l14 = s_i32_1;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l14, 16u32, 58i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l12, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l16, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l16, 17u32, 110i32)?;
            ops::i32_store8(vm, 0, l16, 18u32, 117i32)?;
            ops::i32_store8(vm, 0, l16, 19u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l16, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    'blk_13: {
                        if ops::i64_lt_u(l12, l3) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 17i32, host)?;
                    l18 = s_i32_1;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l18, 16u32, 58i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l18, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                            l20 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, l20, host)?;
                            s_i64_2 = ops::i64_load(vm, 0, l17, 24u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i64_i32_i32_ret_i64(vm, c_map, 11usize, l0, l12, s_i64_2, l20, l6, host)?;
                            l7 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l9, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l5, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l6, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l21)?;
    ops::i32_store(vm, 0, l24, 4u32, l22)?;
    ops::i32_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_f858e1e03ca4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            l10 = 0i32;
            s_i64_0 = ops::i64_load(vm, 0, l5, 32u32)?;
            l11 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 40u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l6)?;
            ops::i32_store(vm, 0, l13, 4u32, l8)?;
            ops::i64_store(vm, 0, l13, 8u32, l9)?;
            ops::i32_store8(vm, 0, l13, 16u32, l10)?;
            ops::i64_store(vm, 0, l13, 24u32, l11)?;
            ops::i32_store(vm, 0, l13, 32u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 12u32)?;
    l16 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l5, 16u32)?;
    l17 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l5, 24u32)?;
    l18 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l19 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 8i64, host)?;
    l20 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l5, 32u32)?;
    l21 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l22 = s_i64_0;
    l23 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l24 = l25;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l19)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l21, host)?;
            l26 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l26, 24u32)?;
            'blk_4: {
                if ops::i64_ne(s_i64_0, l22) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l26, 32u32)?;
                    'blk_5: {
                        if ops::i64_eq(s_i64_0, l20) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l26, 24u32)?;
                            l22 = s_i64_0;
                        } else {
                            break 'blk_2;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l27 = s_i32_3;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 7598827592797417071i64)?;
            ops::i64_store(vm, 0, l27, 24u32, 7306071583668331886i64)?;
            ops::i32_store8(vm, 0, l27, 32u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l0, l21, l3, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    l32 = 0i64;
                    l33 = 0i32;
                    s_i64_0 = ops::i64_load(vm, 0, l28, 32u32)?;
                    l34 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 40u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l29)?;
                    ops::i32_store(vm, 0, l36, 4u32, l31)?;
                    ops::i64_store(vm, 0, l36, 8u32, l32)?;
                    ops::i32_store8(vm, 0, l36, 16u32, l33)?;
                    ops::i64_store(vm, 0, l36, 24u32, l34)?;
                    ops::i32_store(vm, 0, l36, 32u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l24 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l28, 32u32)?;
            l21 = s_i64_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l22 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l23, 1i64, host)?;
            l23 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_9: {
        if l16 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l24, host)?;
            l38 = s_i32_0;
            'blk_10: {
                if ops::i64_eq(l23, 0i64) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    l42 = 0i64;
                    l43 = 0i32;
                    l44 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l46 = s_i32_1;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l46, 16u32, 8223706443442121811i64)?;
                    ops::i64_store(vm, 0, l46, 24u32, 2819364891623978351i64)?;
                    l47 = l46;
                    l48 = l15;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                    l49 = s_i32_1;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l49, 16u32, 58i32)?;
                    ops::i32_store8(vm, 0, l49, 17u32, 39i32)?;
                    ops::i32_store8(vm, 0, l49, 18u32, 32i32)?;
                    ops::i32_store8(vm, 0, l49, 19u32, 97i32)?;
                    ops::i32_store8(vm, 0, l49, 20u32, 116i32)?;
                    ops::i32_store8(vm, 0, l49, 21u32, 32i32)?;
                    l50 = l49;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l17, l18, host)?;
                    l51 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l52, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7306000180027157792i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 2333181702037400675i64)?;
                    ops::i64_store(vm, 0, l52, 32u32, 7793233330051115366i64)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
                    l53 = s_i32_2;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 3404234579737066543i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 2316889138653130300i64)?;
                    ops::i64_store(vm, 0, l53, 32u32, 8241992077759703404i64)?;
                    ops::i32_store8(vm, 0, l53, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l53, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l53, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l53, 43u32, 116i32)?;
                    ops::i32_store8(vm, 0, l53, 44u32, 101i32)?;
                    ops::i32_store8(vm, 0, l53, 45u32, 114i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l53, host)?;
                    l54 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l55 = s_i32_1;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l55, 16u32, l47)?;
                    ops::i32_store(vm, 0, l55, 20u32, l48)?;
                    ops::i32_store(vm, 0, l55, 24u32, l50)?;
                    ops::i32_store(vm, 0, l55, 28u32, l51)?;
                    ops::i32_store(vm, 0, l55, 32u32, l54)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l45, l55, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l39)?;
                    ops::i32_store(vm, 0, l57, 4u32, l41)?;
                    ops::i64_store(vm, 0, l57, 8u32, l42)?;
                    ops::i32_store8(vm, 0, l57, 16u32, l43)?;
                    ops::i64_store(vm, 0, l57, 24u32, l44)?;
                    ops::i32_store(vm, 0, l57, 32u32, l56)?;
                    l58 = l57;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l58);
                } else {
                }
            }
        } else {
        }
    }
    l59 = 1i32;
    l60 = l15;
    l61 = l23;
    l62 = l16;
    l63 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l66 = s_i32_0;
    ops::i32_store8(vm, 0, l66, 0u32, l59)?;
    ops::i32_store(vm, 0, l66, 4u32, l60)?;
    ops::i64_store(vm, 0, l66, 8u32, l61)?;
    ops::i32_store8(vm, 0, l66, 16u32, l62)?;
    ops::i64_store(vm, 0, l66, 24u32, l63)?;
    ops::i32_store(vm, 0, l66, 32u32, l65)?;
    l67 = l66;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_800ae7fa4321(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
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
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = l1;
    'blk_1: {
        if ops::i64_lt_u(l6, l5) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            l7 = 1i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l6, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l8, 32u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, s_i64_2, l3, host)?;
                            l10 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l11 = 0i32;
                                    s_i64_0 = ops::i64_load(vm, 0, l10, 24u32)?;
                                    l12 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 32u32)?;
                                    l13 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
                                    l14 = s_i32_0;
                                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                                    ops::i64_store(vm, 0, l14, 8u32, l12)?;
                                    ops::i32_store(vm, 0, l14, 16u32, l13)?;
                                    l15 = l14;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l15);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l10, 24u32)?;
                            l16 = s_i64_0;
                            'blk_7: {
                                if ops::i64_lt_u(l16, l5) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l16, host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                                    l7 = s_i64_0;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l16, 1i64, host)?;
                                    l6 = s_i64_0;
                                } else {
                                    l6 = l16;
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
                            l6 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l7, 1i64, host)?;
                            l7 = s_i64_0;
                            'blk_10: {
                                if ops::i64_eq(l7, 0i64) != 0 {
                                    l17 = 1i32;
                                    l18 = l6;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                                    l20 = l19;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store8(vm, 0, l21, 0u32, l17)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l18)?;
                                    ops::i32_store(vm, 0, l21, 16u32, l20)?;
                                    l22 = l21;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l22);
                                } else {
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
                    l6 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l23 = 1i32;
            l24 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l23)?;
            ops::i64_store(vm, 0, l27, 8u32, l24)?;
            ops::i32_store(vm, 0, l27, 16u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l28);
        } else {
        }
    }
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                break 'blk_11;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l29, 32u32)?;
                    s_i32_0 = ops::i64_le_u(s_i64_0, l2);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    break 'blk_11;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l30 = 1i32;
    l31 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
    l34 = s_i32_0;
    ops::i32_store8(vm, 0, l34, 0u32, l30)?;
    ops::i64_store(vm, 0, l34, 8u32, l31)?;
    ops::i32_store(vm, 0, l34, 16u32, l33)?;
    l35 = l34;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_6e9d8c123dd5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l66: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l8, l7) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 4i32)), 0u32)?;
            l9 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l9, 17u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                l10 = s_i32_0;
                                l11 = l0;
                                s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                                l13 = s_i32_0;
                                l14 = 0i32;
                                'blk_6: {
                                    'blk_7: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l14, l13) != 0 {
                                            break 'blk_6;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
                                        l15 = s_i32_0;
                                        'blk_8: {
                                            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    l16 = l1;
                                                    l17 = l2;
                                                    l18 = l3;
                                                    l19 = 0i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                    l20 = s_i32_1;
                                                    ops::i32_store(vm, 0, l20, 0u32, l16)?;
                                                    ops::i64_store(vm, 0, l20, 8u32, l17)?;
                                                    ops::i32_store8(vm, 0, l20, 16u32, l18)?;
                                                    ops::i32_store8(vm, 0, l20, 17u32, l19)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l20, host)?;
                                                } else {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l15, host)?;
                                                }
                                            }
                                        }
                                        l14 = ops::i32_add(l14, 1i32);
                                        continue 'blk_7;
                                        break 'blk_7;
                                    }
                                }
                                l21 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
                                l22 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l23 = s_i32_0;
                                ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                l24 = l23;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l25 = s_i32_0;
                                ops::i32_store8(vm, 0, l25, 0u32, l21)?;
                                ops::i32_store(vm, 0, l25, 4u32, l22)?;
                                ops::i32_store(vm, 0, l25, 8u32, l24)?;
                                l26 = l25;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l26);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l9, 16u32)?;
                        'blk_10: {
                            if ops::i32_ne(s_i32_0, l3) != 0 {
                                l27 = 0i32;
                                l28 = l0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l29 = s_i32_0;
                                ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                l30 = s_i32_1;
                                ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                ops::i32_store(vm, 0, l30, 4u32, 20i32)?;
                                ops::i32_store(vm, 0, l30, 8u32, 20i32)?;
                                ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l30, 16u32, 7233184988100130383i64)?;
                                ops::i64_store(vm, 0, l30, 24u32, 7598827592797414501i64)?;
                                ops::i32_store8(vm, 0, l30, 32u32, 110i32)?;
                                ops::i32_store8(vm, 0, l30, 33u32, 101i32)?;
                                ops::i32_store8(vm, 0, l30, 34u32, 32i32)?;
                                ops::i32_store8(vm, 0, l30, 35u32, 39i32)?;
                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, l1, host)?;
                                l31 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                l32 = s_i32_1;
                                ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                ops::i32_store(vm, 0, l32, 4u32, 20i32)?;
                                ops::i32_store(vm, 0, l32, 8u32, 20i32)?;
                                ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l32, 16u32, 8390046051173867559i64)?;
                                ops::i64_store(vm, 0, l32, 24u32, 8461264383218642208i64)?;
                                ops::i32_store8(vm, 0, l32, 32u32, 114i32)?;
                                ops::i32_store8(vm, 0, l32, 33u32, 112i32)?;
                                ops::i32_store8(vm, 0, l32, 34u32, 121i32)?;
                                ops::i32_store8(vm, 0, l32, 35u32, 32i32)?;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                                l33 = s_i32_2;
                                ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                ops::i32_store(vm, 0, l33, 4u32, 27i32)?;
                                ops::i32_store(vm, 0, l33, 8u32, 27i32)?;
                                ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l33, 16u32, 3273676497925467745i64)?;
                                ops::i64_store(vm, 0, l33, 24u32, 7214900126911130739i64)?;
                                ops::i64_store(vm, 0, l33, 32u32, 7598805615169528677i64)?;
                                ops::i32_store8(vm, 0, l33, 40u32, 111i32)?;
                                ops::i32_store8(vm, 0, l33, 41u32, 110i32)?;
                                ops::i32_store8(vm, 0, l33, 42u32, 115i32)?;
                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
                                l34 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l35 = s_i32_1;
                                ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                ops::i32_store(vm, 0, l35, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l35, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l35, 16u32, l31)?;
                                ops::i32_store(vm, 0, l35, 20u32, l34)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, l35, host)?;
                                l36 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l37 = s_i32_0;
                                ops::i32_store8(vm, 0, l37, 0u32, l27)?;
                                ops::i32_store(vm, 0, l37, 4u32, l28)?;
                                ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                vm.deduct_1(host)?;
                                l38 = l37;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l38);
                            } else {
                            }
                        }
                        s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                        'blk_11: {
                            if ops::i64_ne(s_i64_0, l2) != 0 {
                                l39 = 0i32;
                                l40 = l0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                                l42 = s_i32_1;
                                ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                ops::i32_store(vm, 0, l42, 4u32, 19i32)?;
                                ops::i32_store(vm, 0, l42, 8u32, 19i32)?;
                                ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l42, 16u32, 8386662845389893443i64)?;
                                ops::i64_store(vm, 0, l42, 24u32, 7021781903231905385i64)?;
                                ops::i32_store8(vm, 0, l42, 32u32, 109i32)?;
                                ops::i32_store8(vm, 0, l42, 33u32, 101i32)?;
                                ops::i32_store8(vm, 0, l42, 34u32, 116i32)?;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                l43 = s_i32_2;
                                ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                                ops::i32_store(vm, 0, l43, 4u32, 15i32)?;
                                ops::i32_store(vm, 0, l43, 8u32, 15i32)?;
                                ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l43, 16u32, 8389772277102703205i64)?;
                                ops::i32_store8(vm, 0, l43, 24u32, 32i32)?;
                                ops::i32_store8(vm, 0, l43, 25u32, 102i32)?;
                                ops::i32_store8(vm, 0, l43, 26u32, 111i32)?;
                                ops::i32_store8(vm, 0, l43, 27u32, 114i32)?;
                                ops::i32_store8(vm, 0, l43, 28u32, 32i32)?;
                                ops::i32_store8(vm, 0, l43, 29u32, 111i32)?;
                                ops::i32_store8(vm, 0, l43, 30u32, 118i32)?;
                                s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                l44 = s_i32_3;
                                ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                ops::i32_store(vm, 0, l44, 4u32, 15i32)?;
                                ops::i32_store(vm, 0, l44, 8u32, 15i32)?;
                                ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l44, 16u32, 7234298746084553317i64)?;
                                ops::i32_store8(vm, 0, l44, 24u32, 32i32)?;
                                ops::i32_store8(vm, 0, l44, 25u32, 114i32)?;
                                ops::i32_store8(vm, 0, l44, 26u32, 111i32)?;
                                ops::i32_store8(vm, 0, l44, 27u32, 117i32)?;
                                ops::i32_store8(vm, 0, l44, 28u32, 116i32)?;
                                ops::i32_store8(vm, 0, l44, 29u32, 105i32)?;
                                ops::i32_store8(vm, 0, l44, 30u32, 110i32)?;
                                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
                                l45 = s_i32_4;
                                ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                ops::i32_store(vm, 0, l45, 4u32, 3i32)?;
                                ops::i32_store(vm, 0, l45, 8u32, 3i32)?;
                                ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                ops::i32_store8(vm, 0, l45, 16u32, 101i32)?;
                                ops::i32_store8(vm, 0, l45, 17u32, 32i32)?;
                                ops::i32_store8(vm, 0, l45, 18u32, 39i32)?;
                                s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l44, l45, host)?;
                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, s_i32_3, host)?;
                                vm.deduct_1(host)?;
                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, s_i32_2, host)?;
                                l46 = s_i32_1;
                                l47 = l1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                l48 = s_i32_1;
                                ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                ops::i32_store(vm, 0, l48, 4u32, 28i32)?;
                                ops::i32_store(vm, 0, l48, 8u32, 28i32)?;
                                ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l48, 16u32, 7237123112266440743i64)?;
                                ops::i64_store(vm, 0, l48, 24u32, 8101803600778718325i64)?;
                                ops::i64_store(vm, 0, l48, 32u32, 7162254444797639269i64)?;
                                ops::i32_store8(vm, 0, l48, 40u32, 116i32)?;
                                ops::i32_store8(vm, 0, l48, 41u32, 101i32)?;
                                ops::i32_store8(vm, 0, l48, 42u32, 100i32)?;
                                ops::i32_store8(vm, 0, l48, 43u32, 32i32)?;
                                l49 = l48;
                                s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_1, host)?;
                                l50 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                                l51 = s_i32_1;
                                ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                ops::i32_store(vm, 0, l51, 4u32, 21i32)?;
                                ops::i32_store(vm, 0, l51, 8u32, 21i32)?;
                                ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l51, 16u32, 8387230146345660448i64)?;
                                ops::i64_store(vm, 0, l51, 24u32, 7358930347660702309i64)?;
                                ops::i32_store8(vm, 0, l51, 32u32, 111i32)?;
                                ops::i32_store8(vm, 0, l51, 33u32, 117i32)?;
                                ops::i32_store8(vm, 0, l51, 34u32, 110i32)?;
                                ops::i32_store8(vm, 0, l51, 35u32, 100i32)?;
                                ops::i32_store8(vm, 0, l51, 36u32, 32i32)?;
                                l52 = l51;
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l2, host)?;
                                l53 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
                                l54 = s_i32_1;
                                ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                ops::i32_store(vm, 0, l54, 4u32, 6i32)?;
                                ops::i32_store(vm, 0, l54, 8u32, 6i32)?;
                                ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l54, 16u32, l46)?;
                                ops::i32_store(vm, 0, l54, 20u32, l47)?;
                                ops::i32_store(vm, 0, l54, 24u32, l49)?;
                                ops::i32_store(vm, 0, l54, 28u32, l50)?;
                                ops::i32_store(vm, 0, l54, 32u32, l52)?;
                                ops::i32_store(vm, 0, l54, 36u32, l53)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l41, l54, host)?;
                                l55 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l56 = s_i32_0;
                                ops::i32_store8(vm, 0, l56, 0u32, l39)?;
                                ops::i32_store(vm, 0, l56, 4u32, l40)?;
                                ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                l57 = l56;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l57);
                            } else {
                            }
                        }
                        l58 = 1i32;
                        l59 = l0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l60 = s_i32_0;
                        ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                        ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                        l61 = l60;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                        l62 = s_i32_0;
                        ops::i32_store8(vm, 0, l62, 0u32, l58)?;
                        ops::i32_store(vm, 0, l62, 4u32, l59)?;
                        ops::i32_store(vm, 0, l62, 8u32, l61)?;
                        l63 = l62;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l63);
                    } else {
                    }
                }
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l64 = 1i32;
    l65 = l1;
    l66 = l2;
    l67 = l3;
    l68 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l69 = s_i32_1;
    ops::i32_store(vm, 0, l69, 0u32, l65)?;
    ops::i64_store(vm, 0, l69, 8u32, l66)?;
    ops::i32_store8(vm, 0, l69, 16u32, l67)?;
    ops::i32_store8(vm, 0, l69, 17u32, l68)?;
    l70 = l69;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l71 = s_i32_1;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l71, 16u32, l70)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l0, l71, host)?;
    l72 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    l74 = l73;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l75 = s_i32_0;
    ops::i32_store8(vm, 0, l75, 0u32, l64)?;
    ops::i32_store(vm, 0, l75, 4u32, l72)?;
    ops::i32_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_782114581b50(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, l5)?;
    ops::i32_store(vm, 0, l12, 4u32, l7)?;
    ops::i32_store(vm, 0, l12, 8u32, l9)?;
    ops::i32_store(vm, 0, l12, 12u32, l11)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l16 = s_i32_0;
    l17 = l2;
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
                l22 = l21;
                l23 = 0i64;
                l24 = 0i32;
                l25 = 1i32;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                l26 = s_i32_1;
                ops::i32_store(vm, 0, l26, 0u32, l22)?;
                ops::i64_store(vm, 0, l26, 8u32, l23)?;
                ops::i32_store8(vm, 0, l26, 16u32, l24)?;
                ops::i32_store8(vm, 0, l26, 17u32, l25)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l16, l26, host)?;
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l28 = ops::i64_extend_i32_u(s_i32_0);
    l29 = l1;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l29, l28)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l30, 32u32)?;
                    'blk_7: {
                        if ops::i64_ne(s_i64_0, 1i64) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l29, 1i64, host)?;
                    l29 = s_i64_0;
                    continue 'blk_5;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l29, host)?;
            l31 = s_i64_0;
            'blk_9: {
                if ops::i64_ge_u(l31, l28) != 0 {
                    break 'blk_4;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
                    l33 = s_i32_1;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l33, 16u32, 118i32)?;
                    ops::i32_store8(vm, 0, l33, 17u32, 47i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l33, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 12usize, l0, l31, 1i64, l15, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l35 = 0i32;
                            l36 = l13;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 32u32)?;
                            l37 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store8(vm, 0, l38, 0u32, l35)?;
                            ops::i32_store(vm, 0, l38, 4u32, l36)?;
                            ops::i32_store(vm, 0, l38, 8u32, l37)?;
                            l39 = l38;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l39);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l34, 8u32)?;
                    s_i32_3 = ops::i32_load8_u(vm, 0, l34, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 13usize, l27, s_i32_1, s_i64_2, s_i32_3, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l41 = 0i32;
                            l42 = l13;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store(vm, 0, l44, 4u32, l42)?;
                            ops::i32_store(vm, 0, l44, 8u32, l43)?;
                            l45 = l44;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l45);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l27 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l34, 24u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 14usize, l0, s_i64_1, 1i64, l15, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
                    'blk_14: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l47 = 0i32;
                            l48 = l13;
                            s_i32_0 = ops::i32_load(vm, 0, l46, 16u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store(vm, 0, l50, 4u32, l48)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
                    l29 = s_i64_0;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l31, 1i64, host)?;
                    l29 = s_i64_0;
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l52 = 1i32;
    l53 = l15;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l55 = s_i32_0;
    l56 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, l53)?;
    ops::i32_store(vm, 0, l57, 4u32, l54)?;
    ops::i32_store(vm, 0, l57, 8u32, l55)?;
    ops::i32_store(vm, 0, l57, 12u32, l56)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    l60 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l61 = s_i32_0;
    ops::i32_store8(vm, 0, l61, 0u32, l52)?;
    ops::i32_store(vm, 0, l61, 4u32, l58)?;
    ops::i32_store(vm, 0, l61, 8u32, l60)?;
    l62 = l61;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l62);
    }

    #[inline(never)]
    pub fn f_21d7e0f0da05(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l9 = l10;
    l11 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l7)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l12, 32u32)?;
            'blk_4: {
                if ops::i64_le_u(s_i64_0, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l12, 32u32)?;
            'blk_5: {
                if ops::i64_eq(s_i64_0, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l11, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, l3, l4, host)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l15 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                    l17 = l16;
                                    s_i32_0 = ops::i32_load(vm, 0, l14, 32u32)?;
                                    l18 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store8(vm, 0, l19, 0u32, l15)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                                    ops::i32_store(vm, 0, l19, 8u32, l18)?;
                                    l20 = l19;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l20);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l9, l21, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l22 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                    l24 = l23;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                                    l26 = s_i32_1;
                                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                    ops::i32_store(vm, 0, l26, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l26, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l26, 16u32, 8386093285582599492i64)?;
                                    ops::i64_store(vm, 0, l26, 24u32, 7234316415412346981i64)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                                    l27 = s_i32_2;
                                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                    ops::i32_store(vm, 0, l27, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l27, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l27, 16u32, 7308895194176254496i64)?;
                                    ops::i32_store8(vm, 0, l27, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l27, 25u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l27, 26u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l27, 27u32, 109i32)?;
                                    ops::i32_store8(vm, 0, l27, 28u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l27, 29u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l27, 30u32, 39i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l26, l27, host)?;
                                    l28 = s_i32_1;
                                    l29 = l21;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                                    l30 = s_i32_1;
                                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                    ops::i32_store(vm, 0, l30, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l30, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l30, 16u32, 7306080439996325927i64)?;
                                    ops::i32_store8(vm, 0, l30, 24u32, 32i32)?;
                                    l31 = l30;
                                    l32 = l5;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                                    l33 = s_i32_1;
                                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                    ops::i32_store(vm, 0, l33, 4u32, 4i32)?;
                                    ops::i32_store(vm, 0, l33, 8u32, 4i32)?;
                                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l33, 16u32, l28)?;
                                    ops::i32_store(vm, 0, l33, 20u32, l29)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l33, 24u32, l31)?;
                                    ops::i32_store(vm, 0, l33, 28u32, l32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l25, l33, host)?;
                                    l34 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store8(vm, 0, l35, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l35, 4u32, l24)?;
                                    ops::i32_store(vm, 0, l35, 8u32, l34)?;
                                    l36 = l35;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l36);
                                } else {
                                }
                            }
                            l37 = l21;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l38 = s_i32_1;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 16u32, l37)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l9, l38, host)?;
                            l9 = s_i32_0;
                            l39 = l21;
                            s_i64_1 = ops::i64_load(vm, 0, l14, 8u32)?;
                            l40 = s_i64_1;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l14, 16u32)?;
                            l41 = s_i32_1;
                            l42 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l43 = s_i32_1;
                            ops::i32_store(vm, 0, l43, 0u32, l39)?;
                            ops::i64_store(vm, 0, l43, 8u32, l40)?;
                            ops::i32_store8(vm, 0, l43, 16u32, l41)?;
                            ops::i32_store8(vm, 0, l43, 17u32, l42)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l8, l43, host)?;
                            s_i64_1 = ops::i64_load(vm, 0, l14, 24u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 13usize, l0, s_i64_1, l3, l4, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l45 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    s_i32_0 = ops::i32_load(vm, 0, l44, 16u32)?;
                                    l48 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l49 = s_i32_0;
                                    ops::i32_store8(vm, 0, l49, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                                    l50 = l49;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l50);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
                            l11 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                            l51 = s_i32_1;
                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                            ops::i32_store(vm, 0, l51, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l51, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l51, 16u32, 118i32)?;
                            ops::i32_store8(vm, 0, l51, 17u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l51, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l0, l11, l4, host)?;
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
                            l52 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                            l54 = l53;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l56 = s_i32_1;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l56, 16u32, 8223683306486719822i64)?;
                            ops::i64_store(vm, 0, l56, 24u32, 7214878127937582447i64)?;
                            ops::i64_store(vm, 0, l56, 32u32, 7598805615169528677i64)?;
                            ops::i32_store8(vm, 0, l56, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l56, 41u32, 110i32)?;
                            ops::i32_store8(vm, 0, l56, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l56, 43u32, 39i32)?;
                            l57 = l56;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            l58 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                            l59 = s_i32_1;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l59, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l59, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l59, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l59, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l59, 20u32, 32i32)?;
                            l60 = l59;
                            s_i64_1 = ops::i64_load(vm, 0, l12, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l12, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, s_i64_1, s_i64_2, host)?;
                            l61 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                            l62 = s_i32_1;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l62, 16u32, 7305437230073736480i64)?;
                            ops::i64_store(vm, 0, l62, 24u32, 7311709883545579552i64)?;
                            ops::i64_store(vm, 0, l62, 32u32, 2819368215928840292i64)?;
                            ops::i32_store8(vm, 0, l62, 40u32, 99i32)?;
                            ops::i32_store8(vm, 0, l62, 41u32, 111i32)?;
                            ops::i32_store8(vm, 0, l62, 42u32, 110i32)?;
                            ops::i32_store8(vm, 0, l62, 43u32, 115i32)?;
                            ops::i32_store8(vm, 0, l62, 44u32, 116i32)?;
                            ops::i32_store8(vm, 0, l62, 45u32, 39i32)?;
                            ops::i32_store8(vm, 0, l62, 46u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
                            l63 = s_i32_2;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 29i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 29i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 6998705302874058345i64)?;
                            ops::i64_store(vm, 0, l63, 24u32, 2891429035587166752i64)?;
                            ops::i64_store(vm, 0, l63, 32u32, 7144714953963434615i64)?;
                            ops::i32_store8(vm, 0, l63, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l63, 41u32, 110i32)?;
                            ops::i32_store8(vm, 0, l63, 42u32, 115i32)?;
                            ops::i32_store8(vm, 0, l63, 43u32, 116i32)?;
                            ops::i32_store8(vm, 0, l63, 44u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                            l64 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            l65 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                            l66 = s_i32_1;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l66, 16u32, 32i32)?;
                            ops::i32_store8(vm, 0, l66, 17u32, 46i32)?;
                            ops::i32_store8(vm, 0, l66, 18u32, 46i32)?;
                            ops::i32_store8(vm, 0, l66, 19u32, 46i32)?;
                            ops::i32_store8(vm, 0, l66, 20u32, 39i32)?;
                            ops::i32_store8(vm, 0, l66, 21u32, 41i32)?;
                            l67 = l66;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l68 = s_i32_1;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 7i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l68, 8u32, 7i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l68, 16u32, l57)?;
                            ops::i32_store(vm, 0, l68, 20u32, l58)?;
                            ops::i32_store(vm, 0, l68, 24u32, l60)?;
                            ops::i32_store(vm, 0, l68, 28u32, l61)?;
                            ops::i32_store(vm, 0, l68, 32u32, l64)?;
                            ops::i32_store(vm, 0, l68, 36u32, l65)?;
                            ops::i32_store(vm, 0, l68, 40u32, l67)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l55, l68, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store8(vm, 0, l70, 0u32, l52)?;
                            ops::i32_store(vm, 0, l70, 4u32, l54)?;
                            ops::i32_store(vm, 0, l70, 8u32, l69)?;
                            l71 = l70;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l71);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
            l11 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l72 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l8, host)?;
    l73 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
    l75 = l74;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l76 = s_i32_0;
    ops::i32_store8(vm, 0, l76, 0u32, l72)?;
    ops::i32_store(vm, 0, l76, 4u32, l73)?;
    ops::i32_store(vm, 0, l76, 8u32, l75)?;
    l77 = l76;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_2f7f84c6458b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l6 = s_i32_0;
    vm.memory_copy(0, 0, l6, l4, 44i32, host)?;
    ops::i64_store(vm, 0, l6, 0u32, l5)?;
    l7 = l6;
    l8 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l9 = s_i32_0;
    vm.memory_copy(0, 0, l9, l7, 44i32, host)?;
    ops::i32_store8(vm, 0, l9, 28u32, l8)?;
    l10 = l9;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_a298a4cb27e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l4 = l1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l5, 16u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l7 = s_i32_0;
    vm.memory_copy(0, 0, l7, l3, 44i32, host)?;
    ops::i32_store(vm, 0, l7, 20u32, l6)?;
    l8 = l7;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_5f17f04af3d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l5 = s_i32_0;
    vm.memory_copy(0, 0, l5, l3, 44i32, host)?;
    ops::i32_store(vm, 0, l5, 20u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_e72e0f0be48b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l3 = l0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l1)) != 0 {
                break 'blk_2;
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_9f6c0d22cc6b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, l2, l4, s_i32_4, 1i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            l10 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l12 = s_i32_0;
            vm.memory_copy(0, 0, l12, l10, 44i32, host)?;
            ops::i64_store(vm, 0, l12, 0u32, l11)?;
            l13 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l9)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 1u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            l18 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l20 = s_i32_0;
            vm.memory_copy(0, 0, l20, l18, 44i32, host)?;
            ops::i64_store(vm, 0, l20, 0u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 2334956331002456397i64)?;
            l24 = l23;
            l25 = l6;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l26, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 17u32, 102i32)?;
            ops::i32_store8(vm, 0, l26, 18u32, 111i32)?;
            ops::i32_store8(vm, 0, l26, 19u32, 114i32)?;
            ops::i32_store8(vm, 0, l26, 20u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 21u32, 39i32)?;
            l27 = l26;
            l28 = l5;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7598824234171965479i64)?;
            ops::i32_store8(vm, 0, l29, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l29, 25u32, 103i32)?;
            ops::i32_store8(vm, 0, l29, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l29, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 29u32, 32i32)?;
            l30 = l29;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l2, l3, host)?;
            l31 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l32, 16u32, l24)?;
            ops::i32_store(vm, 0, l32, 20u32, l25)?;
            ops::i32_store(vm, 0, l32, 24u32, l27)?;
            ops::i32_store(vm, 0, l32, 28u32, l28)?;
            ops::i32_store(vm, 0, l32, 32u32, l30)?;
            ops::i32_store(vm, 0, l32, 36u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l17)?;
            ops::i32_store(vm, 0, l34, 4u32, l21)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l35);
        } else {
        }
    }
    l36 = 1i32;
    l37 = l1;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l38 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l39 = s_i32_0;
    vm.memory_copy(0, 0, l39, l37, 44i32, host)?;
    ops::i64_store(vm, 0, l39, 0u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l43 = s_i32_0;
    ops::i32_store8(vm, 0, l43, 0u32, l36)?;
    ops::i32_store(vm, 0, l43, 4u32, l40)?;
    ops::i32_store(vm, 0, l43, 8u32, l42)?;
    l44 = l43;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_b59b881d606c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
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
    let mut l17: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, l2, l4, s_i32_4, 1i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = 0i32;
            l9 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l11 = s_i32_0;
            vm.memory_copy(0, 0, l11, l9, 44i32, host)?;
            ops::i64_store(vm, 0, l11, 0u32, l10)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l7, 16u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l8)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 1u32)?;
    l16 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    l17 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l16, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, 0i32, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l16, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            l25 = l1;
            l26 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l27 = s_i32_0;
            vm.memory_copy(0, 0, l27, l25, 44i32, host)?;
            ops::i64_store(vm, 0, l27, 0u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l24)?;
            ops::i32_store(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l17, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
        } else {
            s_i64_0 = l2;
        }
    }
    l34 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 32u32)?;
        } else {
            s_i64_0 = l3;
        }
    }
    l35 = s_i64_0;
    l36 = 0i32;
    l37 = l1;
    l38 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l39 = s_i32_0;
    vm.memory_copy(0, 0, l39, l37, 44i32, host)?;
    ops::i64_store(vm, 0, l39, 0u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
    l42 = s_i32_1;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 29i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 29i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l42, 16u32, 8386658464824651349i64)?;
    ops::i64_store(vm, 0, l42, 24u32, 7021802829465543781i64)?;
    ops::i64_store(vm, 0, l42, 32u32, 7954884667833999648i64)?;
    ops::i32_store8(vm, 0, l42, 40u32, 116i32)?;
    ops::i32_store8(vm, 0, l42, 41u32, 32i32)?;
    ops::i32_store8(vm, 0, l42, 42u32, 97i32)?;
    ops::i32_store8(vm, 0, l42, 43u32, 116i32)?;
    ops::i32_store8(vm, 0, l42, 44u32, 32i32)?;
    l43 = l42;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l34, l35, host)?;
    l44 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l45 = s_i32_1;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l45, 16u32, 2819379146804060448i64)?;
    l46 = l45;
    l47 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l48, 16u32, 7598824234171965479i64)?;
    ops::i32_store8(vm, 0, l48, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l48, 25u32, 103i32)?;
    ops::i32_store8(vm, 0, l48, 26u32, 32i32)?;
    ops::i32_store8(vm, 0, l48, 27u32, 97i32)?;
    ops::i32_store8(vm, 0, l48, 28u32, 116i32)?;
    ops::i32_store8(vm, 0, l48, 29u32, 32i32)?;
    l49 = l48;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l2, l3, host)?;
    l50 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 31i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 31i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l51, 16u32, 8032487026028980256i64)?;
    ops::i64_store(vm, 0, l51, 24u32, 8387223622240313461i64)?;
    ops::i64_store(vm, 0, l51, 32u32, 2337214413078865696i64)?;
    ops::i32_store8(vm, 0, l51, 40u32, 99i32)?;
    ops::i32_store8(vm, 0, l51, 41u32, 108i32)?;
    ops::i32_store8(vm, 0, l51, 42u32, 111i32)?;
    ops::i32_store8(vm, 0, l51, 43u32, 115i32)?;
    ops::i32_store8(vm, 0, l51, 44u32, 101i32)?;
    ops::i32_store8(vm, 0, l51, 45u32, 32i32)?;
    ops::i32_store8(vm, 0, l51, 46u32, 39i32)?;
    l52 = l51;
    l53 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l54 = s_i32_1;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l54, 17u32, 63i32)?;
    ops::i32_store8(vm, 0, l54, 18u32, 41i32)?;
    l55 = l54;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
    l56 = s_i32_1;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l56, 16u32, l43)?;
    ops::i32_store(vm, 0, l56, 20u32, l44)?;
    ops::i32_store(vm, 0, l56, 24u32, l46)?;
    ops::i32_store(vm, 0, l56, 28u32, l47)?;
    ops::i32_store(vm, 0, l56, 32u32, l49)?;
    ops::i32_store(vm, 0, l56, 36u32, l50)?;
    ops::i32_store(vm, 0, l56, 40u32, l52)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l56, 44u32, l53)?;
    ops::i32_store(vm, 0, l56, 48u32, l55)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l56, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l58 = s_i32_0;
    ops::i32_store8(vm, 0, l58, 0u32, l36)?;
    ops::i32_store(vm, 0, l58, 4u32, l40)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_46a51e46bdbe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l24: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, 1i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l6 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 16u32)?;
    l7 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 24u32)?;
    l8 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i64_gt_u(l8, 0i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l9, 16u32, 101i32)?;
                    ops::i32_store8(vm, 0, l9, 17u32, 108i32)?;
                    ops::i32_store8(vm, 0, l9, 18u32, 105i32)?;
                    ops::i32_store8(vm, 0, l9, 19u32, 102i32)?;
                    s_i32_0 = l9;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l10, 16u32, 101i32)?;
                    ops::i32_store8(vm, 0, l10, 17u32, 108i32)?;
                    ops::i32_store8(vm, 0, l10, 18u32, 115i32)?;
                    ops::i32_store8(vm, 0, l10, 19u32, 101i32)?;
                    s_i32_0 = l10;
                }
            }
            l11 = s_i32_0;
            l12 = 0i32;
            l13 = l5;
            l14 = l6;
            l15 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 45i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 8246126593583510085i64)?;
            ops::i64_store(vm, 0, l17, 24u32, 8028075772459708527i64)?;
            ops::i64_store(vm, 0, l17, 32u32, 7453016944692830318i64)?;
            ops::i32_store8(vm, 0, l17, 40u32, 115i32)?;
            ops::i32_store8(vm, 0, l17, 41u32, 32i32)?;
            ops::i32_store8(vm, 0, l17, 42u32, 111i32)?;
            ops::i32_store8(vm, 0, l17, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l17, 44u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 47i32, host)?;
            l18 = s_i32_2;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 7233173991608117364i64)?;
            ops::i64_store(vm, 0, l18, 24u32, 4568454488782237289i64)?;
            ops::i64_store(vm, 0, l18, 32u32, 8243109542031925287i64)?;
            ops::i32_store8(vm, 0, l18, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l18, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l18, 42u32, 104i32)?;
            ops::i32_store8(vm, 0, l18, 43u32, 97i32)?;
            ops::i32_store8(vm, 0, l18, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l18, 45u32, 32i32)?;
            ops::i32_store8(vm, 0, l18, 46u32, 39i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            l19 = s_i32_1;
            l20 = l11;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l21, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l21, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l21, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l21, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l21, 20u32, 32i32)?;
            l22 = l21;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l6, l7, host)?;
            l23 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l24, 16u32, l19)?;
            ops::i32_store(vm, 0, l24, 20u32, l20)?;
            ops::i32_store(vm, 0, l24, 24u32, l22)?;
            ops::i32_store(vm, 0, l24, 28u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            vm.deduct_1(host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l12)?;
            ops::i32_store8(vm, 0, l26, 1u32, l13)?;
            ops::i64_store(vm, 0, l26, 8u32, l14)?;
            ops::i64_store(vm, 0, l26, 16u32, l15)?;
            ops::i32_store(vm, 0, l26, 24u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l27);
        } else {
        }
    }
    l28 = 1i32;
    l29 = l5;
    l30 = l6;
    l31 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l34 = s_i32_0;
    ops::i32_store8(vm, 0, l34, 0u32, l28)?;
    ops::i32_store8(vm, 0, l34, 1u32, l29)?;
    ops::i64_store(vm, 0, l34, 8u32, l30)?;
    ops::i64_store(vm, 0, l34, 16u32, l31)?;
    ops::i32_store(vm, 0, l34, 24u32, l33)?;
    l35 = l34;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_0e27547ba06d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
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
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, 0i64, 0i32, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i64_0 = ops::i64_load(vm, 0, l6, 16u32)?;
            l11 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 24u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l7)?;
            ops::i32_store8(vm, 0, l13, 1u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i64_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 16u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l6, 16u32)?;
    l15 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l16 = 0i32;
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 7575164989957826080i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7307484473496331620i64)?;
            ops::i32_store8(vm, 0, l22, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l22, 41u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l23 = s_i32_2;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 4193470781295981167i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 2827829992907237692i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 2819379146804060448i64)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l23, host)?;
            l24 = s_i32_1;
            l25 = l4;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l26, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l26, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l26, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l26, 20u32, 32i32)?;
            l27 = l26;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l2, l3, host)?;
            l28 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l29, 16u32, l24)?;
            ops::i32_store(vm, 0, l29, 20u32, l25)?;
            ops::i32_store(vm, 0, l29, 24u32, l27)?;
            ops::i32_store(vm, 0, l29, 28u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l31 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l31, 0u32, l16)?;
            ops::i32_store8(vm, 0, l31, 1u32, l17)?;
            ops::i32_store(vm, 0, l31, 4u32, l19)?;
            ops::i64_store(vm, 0, l31, 8u32, l20)?;
            ops::i32_store(vm, 0, l31, 16u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l15, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l34 = 0i32;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            l38 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 7575164989957826080i64)?;
            ops::i64_store(vm, 0, l40, 32u32, 7307484473496331620i64)?;
            ops::i32_store8(vm, 0, l40, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l40, 41u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l41 = s_i32_2;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 4193470781295981167i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 2827829992907237692i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 2819379146804060448i64)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l40, l41, host)?;
            l42 = s_i32_1;
            l43 = l4;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l44, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l44, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l44, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l44, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l44, 20u32, 32i32)?;
            l45 = l44;
            s_i64_1 = ops::i64_load(vm, 0, l33, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l33, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l46 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 16u32, l42)?;
            ops::i32_store(vm, 0, l47, 20u32, l43)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 24u32, l45)?;
            ops::i32_store(vm, 0, l47, 28u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, l47, host)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l34)?;
            ops::i32_store8(vm, 0, l49, 1u32, l35)?;
            ops::i32_store(vm, 0, l49, 4u32, l37)?;
            ops::i64_store(vm, 0, l49, 8u32, l38)?;
            ops::i32_store(vm, 0, l49, 16u32, l48)?;
            l50 = l49;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l51, 0i64, 4i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l52 = s_i32_1;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l52, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l52, 17u32, 51i32)?;
            ops::i32_store8(vm, 0, l52, 18u32, 50i32)?;
            ops::i32_store8(vm, 0, l52, 19u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l52, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 10usize, l0, l15, l2, l3, l4, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            l54 = s_i32_0;
            l55 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l56 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l53, 8u32)?;
            l57 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 16u32)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l54)?;
            ops::i32_store8(vm, 0, l59, 1u32, l55)?;
            ops::i32_store(vm, 0, l59, 4u32, l56)?;
            ops::i64_store(vm, 0, l59, 8u32, l57)?;
            ops::i32_store(vm, 0, l59, 16u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l61 = s_i32_1;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l61, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l51, l61, host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l63 = 0i32;
            l64 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            l67 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l69 = s_i32_1;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 37i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l69, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l69, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l69, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l69, 32u32, 7236270204636918373i64)?;
            ops::i64_store(vm, 0, l69, 40u32, 7379557481919572256i64)?;
            ops::i32_store8(vm, 0, l69, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l69, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l69, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l69, 51u32, 32i32)?;
            ops::i32_store8(vm, 0, l69, 52u32, 39i32)?;
            l70 = l69;
            l71 = l51;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l72 = s_i32_1;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l72, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l72, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l72, 18u32, 105i32)?;
            ops::i32_store8(vm, 0, l72, 19u32, 110i32)?;
            ops::i32_store8(vm, 0, l72, 20u32, 32i32)?;
            ops::i32_store8(vm, 0, l72, 21u32, 39i32)?;
            l73 = l72;
            l74 = l4;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l75 = s_i32_1;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l75, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l75, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l75, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l75, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l75, 20u32, 32i32)?;
            l76 = l75;
            s_i64_1 = ops::i64_load(vm, 0, l33, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l33, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l77 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l78 = s_i32_1;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l78, 16u32, 2334399978102269984i64)?;
            ops::i32_store8(vm, 0, l78, 24u32, 39i32)?;
            l79 = l78;
            l80 = l51;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l81 = s_i32_1;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l81, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l81, 17u32, 39i32)?;
            ops::i32_store8(vm, 0, l81, 18u32, 41i32)?;
            l82 = l81;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l83, 16u32, l70)?;
            ops::i32_store(vm, 0, l83, 20u32, l71)?;
            ops::i32_store(vm, 0, l83, 24u32, l73)?;
            ops::i32_store(vm, 0, l83, 28u32, l74)?;
            ops::i32_store(vm, 0, l83, 32u32, l76)?;
            ops::i32_store(vm, 0, l83, 36u32, l77)?;
            ops::i32_store(vm, 0, l83, 40u32, l79)?;
            ops::i32_store(vm, 0, l83, 44u32, l80)?;
            ops::i32_store(vm, 0, l83, 48u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l68, l83, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l63)?;
            ops::i32_store8(vm, 0, l85, 1u32, l64)?;
            ops::i32_store(vm, 0, l85, 4u32, l66)?;
            ops::i64_store(vm, 0, l85, 8u32, l67)?;
            ops::i32_store(vm, 0, l85, 16u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l86);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
    l87 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l33, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l33, 32u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l88 = s_i32_3;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l88, 16u32, 7359009761644409971i64)?;
    ops::i32_store8(vm, 0, l88, 24u32, 105i32)?;
    ops::i32_store8(vm, 0, l88, 25u32, 101i32)?;
    ops::i32_store8(vm, 0, l88, 26u32, 108i32)?;
    ops::i32_store8(vm, 0, l88, 27u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 12usize, l87, s_i64_1, s_i64_2, l88, host)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
    'blk_7: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l90 = 0i32;
            l91 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            l94 = l15;
            l95 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l90)?;
            ops::i32_store8(vm, 0, l96, 1u32, l91)?;
            ops::i32_store(vm, 0, l96, 4u32, l93)?;
            ops::i64_store(vm, 0, l96, 8u32, l94)?;
            ops::i32_store(vm, 0, l96, 16u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l97);
        } else {
        }
    }
    l98 = 1i32;
    l99 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l87, host)?;
    l100 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l15, 1i64, host)?;
    l101 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
    l103 = l102;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l104 = s_i32_0;
    ops::i32_store8(vm, 0, l104, 0u32, l98)?;
    ops::i32_store8(vm, 0, l104, 1u32, l99)?;
    ops::i32_store(vm, 0, l104, 4u32, l100)?;
    ops::i64_store(vm, 0, l104, 8u32, l101)?;
    ops::i32_store(vm, 0, l104, 16u32, l103)?;
    l105 = l104;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l105);
    }

    #[inline(never)]
    pub fn f_cf0f252c893e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l6 = s_i32_0;
    vm.memory_copy(0, 0, l6, l4, 28i32, host)?;
    ops::i64_store(vm, 0, l6, 0u32, l5)?;
    l7 = l6;
    l8 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l9 = s_i32_0;
    vm.memory_copy(0, 0, l9, l7, 28i32, host)?;
    ops::i32_store8(vm, 0, l9, 24u32, l8)?;
    l10 = l9;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_19d8c6f3a944(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l4 = l1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l5, 16u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l7 = s_i32_0;
    vm.memory_copy(0, 0, l7, l3, 28i32, host)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    l8 = l7;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_bfb2b3ae8cdd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l5 = s_i32_0;
    vm.memory_copy(0, 0, l5, l3, 28i32, host)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_f33ead4112a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l1, 20u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, l2, l4, s_i32_4, 0i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            l10 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            vm.memory_copy(0, 0, l12, l10, 28i32, host)?;
            ops::i64_store(vm, 0, l12, 0u32, l11)?;
            l13 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l9)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 1u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            l18 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l20 = s_i32_0;
            vm.memory_copy(0, 0, l20, l18, 28i32, host)?;
            ops::i64_store(vm, 0, l20, 0u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 2334956331002456397i64)?;
            l24 = l23;
            l25 = l6;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l26, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 17u32, 102i32)?;
            ops::i32_store8(vm, 0, l26, 18u32, 111i32)?;
            ops::i32_store8(vm, 0, l26, 19u32, 114i32)?;
            ops::i32_store8(vm, 0, l26, 20u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 21u32, 39i32)?;
            l27 = l26;
            l28 = l5;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7598824234171965479i64)?;
            ops::i32_store8(vm, 0, l29, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l29, 25u32, 103i32)?;
            ops::i32_store8(vm, 0, l29, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l29, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 29u32, 32i32)?;
            l30 = l29;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l2, l3, host)?;
            l31 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l32, 16u32, l24)?;
            ops::i32_store(vm, 0, l32, 20u32, l25)?;
            ops::i32_store(vm, 0, l32, 24u32, l27)?;
            ops::i32_store(vm, 0, l32, 28u32, l28)?;
            ops::i32_store(vm, 0, l32, 32u32, l30)?;
            ops::i32_store(vm, 0, l32, 36u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l17)?;
            ops::i32_store(vm, 0, l34, 4u32, l21)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l35);
        } else {
        }
    }
    l36 = 1i32;
    l37 = l1;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l38 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l39 = s_i32_0;
    vm.memory_copy(0, 0, l39, l37, 28i32, host)?;
    ops::i64_store(vm, 0, l39, 0u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l43 = s_i32_0;
    ops::i32_store8(vm, 0, l43, 0u32, l36)?;
    ops::i32_store(vm, 0, l43, 4u32, l40)?;
    ops::i32_store(vm, 0, l43, 8u32, l42)?;
    l44 = l43;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_f6a254fb5b87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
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
    let mut l17: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l1, 20u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, l2, l4, s_i32_4, 0i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = 0i32;
            l9 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l11 = s_i32_0;
            vm.memory_copy(0, 0, l11, l9, 28i32, host)?;
            ops::i64_store(vm, 0, l11, 0u32, l10)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l7, 16u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l8)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 1u32)?;
    l16 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    l17 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l16, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, 0i32, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l16, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            l25 = l1;
            l26 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l27 = s_i32_0;
            vm.memory_copy(0, 0, l27, l25, 28i32, host)?;
            ops::i64_store(vm, 0, l27, 0u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l24)?;
            ops::i32_store(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l17, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
        } else {
            s_i64_0 = l2;
        }
    }
    l34 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 32u32)?;
        } else {
            s_i64_0 = l3;
        }
    }
    l35 = s_i64_0;
    l36 = 0i32;
    l37 = l1;
    l38 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l39 = s_i32_0;
    vm.memory_copy(0, 0, l39, l37, 28i32, host)?;
    ops::i64_store(vm, 0, l39, 0u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
    l42 = s_i32_1;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 29i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 29i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l42, 16u32, 8386658464824651349i64)?;
    ops::i64_store(vm, 0, l42, 24u32, 7021802829465543781i64)?;
    ops::i64_store(vm, 0, l42, 32u32, 7954884667833999648i64)?;
    ops::i32_store8(vm, 0, l42, 40u32, 116i32)?;
    ops::i32_store8(vm, 0, l42, 41u32, 32i32)?;
    ops::i32_store8(vm, 0, l42, 42u32, 97i32)?;
    ops::i32_store8(vm, 0, l42, 43u32, 116i32)?;
    ops::i32_store8(vm, 0, l42, 44u32, 32i32)?;
    l43 = l42;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l34, l35, host)?;
    l44 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l45 = s_i32_1;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l45, 16u32, 2819379146804060448i64)?;
    l46 = l45;
    l47 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l48, 16u32, 7598824234171965479i64)?;
    ops::i32_store8(vm, 0, l48, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l48, 25u32, 103i32)?;
    ops::i32_store8(vm, 0, l48, 26u32, 32i32)?;
    ops::i32_store8(vm, 0, l48, 27u32, 97i32)?;
    ops::i32_store8(vm, 0, l48, 28u32, 116i32)?;
    ops::i32_store8(vm, 0, l48, 29u32, 32i32)?;
    l49 = l48;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l2, l3, host)?;
    l50 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 31i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 31i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l51, 16u32, 8032487026028980256i64)?;
    ops::i64_store(vm, 0, l51, 24u32, 8387223622240313461i64)?;
    ops::i64_store(vm, 0, l51, 32u32, 2337214413078865696i64)?;
    ops::i32_store8(vm, 0, l51, 40u32, 99i32)?;
    ops::i32_store8(vm, 0, l51, 41u32, 108i32)?;
    ops::i32_store8(vm, 0, l51, 42u32, 111i32)?;
    ops::i32_store8(vm, 0, l51, 43u32, 115i32)?;
    ops::i32_store8(vm, 0, l51, 44u32, 101i32)?;
    ops::i32_store8(vm, 0, l51, 45u32, 32i32)?;
    ops::i32_store8(vm, 0, l51, 46u32, 39i32)?;
    l52 = l51;
    l53 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l54 = s_i32_1;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l54, 17u32, 63i32)?;
    ops::i32_store8(vm, 0, l54, 18u32, 41i32)?;
    l55 = l54;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
    l56 = s_i32_1;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l56, 16u32, l43)?;
    ops::i32_store(vm, 0, l56, 20u32, l44)?;
    ops::i32_store(vm, 0, l56, 24u32, l46)?;
    ops::i32_store(vm, 0, l56, 28u32, l47)?;
    ops::i32_store(vm, 0, l56, 32u32, l49)?;
    ops::i32_store(vm, 0, l56, 36u32, l50)?;
    ops::i32_store(vm, 0, l56, 40u32, l52)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l56, 44u32, l53)?;
    ops::i32_store(vm, 0, l56, 48u32, l55)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l56, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l58 = s_i32_0;
    ops::i32_store8(vm, 0, l58, 0u32, l36)?;
    ops::i32_store(vm, 0, l58, 4u32, l40)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_e1d68cbb7984(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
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
    let mut l21: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l6 = s_i32_0;
    l7 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i64_1 = ops::i64_load(vm, 0, l7, 0u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l7, 20u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i64_1, l2, l3, s_i32_4, 0i32, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    l12 = l7;
                    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                    l13 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l14 = s_i32_0;
                    vm.memory_copy(0, 0, l14, l12, 28i32, host)?;
                    ops::i64_store(vm, 0, l14, 0u32, l13)?;
                    l15 = l14;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l9)?;
                    ops::i32_store(vm, 0, l17, 4u32, l11)?;
                    ops::i32_store(vm, 0, l17, 8u32, l15)?;
                    ops::i32_store(vm, 0, l17, 12u32, l16)?;
                    l18 = l17;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l18);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 1u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, 2i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l7, s_i64_1, 0i32, host)?;
                    l7 = s_i32_0;
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, 1i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l20 = l7;
                    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                    l21 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l22 = s_i32_0;
                    vm.memory_copy(0, 0, l22, l20, 28i32, host)?;
                    ops::i64_store(vm, 0, l22, 0u32, l21)?;
                    l7 = l22;
                    break 'blk_1;
                } else {
                }
            }
            l23 = l7;
            s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
            l24 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l25 = s_i32_1;
            vm.memory_copy(0, 0, l25, l23, 28i32, host)?;
            ops::i64_store(vm, 0, l25, 0u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l25, l4, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l27 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l27)?;
                    ops::i32_store(vm, 0, l32, 4u32, l29)?;
                    ops::i32_store(vm, 0, l32, 8u32, l30)?;
                    ops::i32_store(vm, 0, l32, 12u32, l31)?;
                    l33 = l32;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l33);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
            l7 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
    l35 = s_i32_0;
    l36 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store8(vm, 0, l39, 0u32, l34)?;
    ops::i32_store(vm, 0, l39, 4u32, l35)?;
    ops::i32_store(vm, 0, l39, 8u32, l36)?;
    ops::i32_store(vm, 0, l39, 12u32, l38)?;
    l40 = l39;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_85a2d7a02ec7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l6, l2, l3, host)?;
    l7 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l3, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l7, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, l3, s_i64_3, l4, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l6, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store8(vm, 0, l13, 0u32, l9)?;
    ops::i32_store(vm, 0, l13, 4u32, l10)?;
    ops::i32_store(vm, 0, l13, 8u32, l11)?;
    ops::i32_store(vm, 0, l13, 12u32, l12)?;
    l14 = l13;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_ff34f3ccf9aa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l5 = s_i32_0;
    l7 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l10 = s_i32_0;
    vm.memory_copy(0, 0, l10, l7, 28i32, host)?;
    ops::i32_store(vm, 0, l10, 20u32, l9)?;
    l6 = l10;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l11 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i64_1 = ops::i64_load(vm, 0, l6, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, 0i64, 0i32, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    l16 = l6;
                    s_i64_0 = ops::i64_load(vm, 0, l12, 16u32)?;
                    l17 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l18 = s_i32_0;
                    vm.memory_copy(0, 0, l18, l16, 28i32, host)?;
                    ops::i64_store(vm, 0, l18, 0u32, l17)?;
                    l19 = l18;
                    l20 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l21 = s_i32_0;
                    vm.memory_copy(0, 0, l21, l19, 28i32, host)?;
                    ops::i32_store(vm, 0, l21, 20u32, l20)?;
                    l22 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, l12, 24u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l13)?;
                    ops::i32_store(vm, 0, l24, 4u32, l15)?;
                    ops::i32_store(vm, 0, l24, 8u32, l22)?;
                    ops::i32_store(vm, 0, l24, 12u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l25);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l12, 16u32)?;
            l26 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l27 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    l30 = l6;
                    l31 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l32 = s_i32_0;
                    vm.memory_copy(0, 0, l32, l30, 28i32, host)?;
                    ops::i64_store(vm, 0, l32, 0u32, l31)?;
                    l33 = l32;
                    l34 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l35 = s_i32_0;
                    vm.memory_copy(0, 0, l35, l33, 28i32, host)?;
                    ops::i32_store(vm, 0, l35, 20u32, l34)?;
                    l36 = l35;
                    l37 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l27)?;
                    ops::i32_store(vm, 0, l38, 4u32, l29)?;
                    ops::i32_store(vm, 0, l38, 8u32, l36)?;
                    ops::i32_store(vm, 0, l38, 12u32, l37)?;
                    l39 = l38;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l39);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l26, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l6, s_i64_1, 0i32, host)?;
                    l40 = s_i32_0;
                    l41 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l42 = s_i32_0;
                    vm.memory_copy(0, 0, l42, l40, 28i32, host)?;
                    ops::i32_store(vm, 0, l42, 20u32, l41)?;
                    l6 = l42;
                    l43 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l11, host)?;
                    l44 = s_i32_0;
                    l45 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store8(vm, 0, l48, 0u32, l43)?;
                    ops::i32_store(vm, 0, l48, 4u32, l44)?;
                    ops::i32_store(vm, 0, l48, 8u32, l45)?;
                    ops::i32_store(vm, 0, l48, 12u32, l47)?;
                    l49 = l48;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l49);
                } else {
                }
            }
            l50 = l6;
            l51 = l26;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l52 = s_i32_1;
            vm.memory_copy(0, 0, l52, l50, 28i32, host)?;
            ops::i64_store(vm, 0, l52, 0u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, l52, l3, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l54 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                    l57 = s_i32_0;
                    l58 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l59 = s_i32_0;
                    vm.memory_copy(0, 0, l59, l57, 28i32, host)?;
                    ops::i32_store(vm, 0, l59, 20u32, l58)?;
                    l60 = l59;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 12u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l54)?;
                    ops::i32_store(vm, 0, l62, 4u32, l56)?;
                    ops::i32_store(vm, 0, l62, 8u32, l60)?;
                    ops::i32_store(vm, 0, l62, 12u32, l61)?;
                    l63 = l62;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l63);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l6 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l64 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l11, host)?;
    l65 = s_i32_0;
    l66 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l69 = s_i32_0;
    ops::i32_store8(vm, 0, l69, 0u32, l64)?;
    ops::i32_store(vm, 0, l69, 4u32, l65)?;
    ops::i32_store(vm, 0, l69, 8u32, l66)?;
    ops::i32_store(vm, 0, l69, 12u32, l68)?;
    l70 = l69;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l70);
    }

    #[inline(never)]
    pub fn f_a11d4dd6049f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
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
    let mut l36: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_4 = ops::i32_load8_u(vm, 0, l1, 25u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_5;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l10 = l4;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l11 = s_i32_6;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 32i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l11, 19u32, 32i32)?;
    l12 = l11;
    s_i32_6 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    l13 = s_i32_6;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l14 = s_i32_6;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 16u32, l10)?;
    ops::i32_store(vm, 0, l14, 20u32, l12)?;
    ops::i32_store(vm, 0, l14, 24u32, l13)?;
    s_i32_5 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l2, l3, s_i32_4, s_i32_5, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
            ops::i32_store(vm, 0, l21, 4u32, l18)?;
            ops::i32_store(vm, 0, l21, 8u32, l19)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l24 = s_i32_0;
    l26 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
    l27 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l28 = s_i32_1;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 16u32, l27)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l28, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l30 = s_i32_0;
    vm.memory_copy(0, 0, l30, l26, 28i32, host)?;
    ops::i32_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l34 = s_i32_0;
    vm.memory_copy(0, 0, l34, l31, 28i32, host)?;
    ops::i32_store(vm, 0, l34, 20u32, l33)?;
    l25 = l34;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
    l35 = s_i32_0;
    l36 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_2;
            }
            s_i64_1 = ops::i64_load(vm, 0, l25, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, l2, 0i32, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l38 = l25;
                    s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
                    l39 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l40 = s_i32_0;
                    vm.memory_copy(0, 0, l40, l38, 28i32, host)?;
                    ops::i64_store(vm, 0, l40, 0u32, l39)?;
                    l41 = l40;
                    l42 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l43 = s_i32_0;
                    vm.memory_copy(0, 0, l43, l41, 28i32, host)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    l45 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l46 = s_i32_0;
                    vm.memory_copy(0, 0, l46, l44, 28i32, host)?;
                    ops::i32_store(vm, 0, l46, 20u32, l45)?;
                    l25 = l46;
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    l50 = l25;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 24u32)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l47)?;
                    ops::i32_store(vm, 0, l52, 4u32, l49)?;
                    ops::i32_store(vm, 0, l52, 8u32, l50)?;
                    ops::i32_store(vm, 0, l52, 12u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l54 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l55 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l35, l56, host)?;
                } else {
                }
            }
            l57 = l25;
            s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
            l58 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l59 = s_i32_0;
            vm.memory_copy(0, 0, l59, l57, 28i32, host)?;
            ops::i64_store(vm, 0, l59, 0u32, l58)?;
            l25 = l59;
            s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
            l60 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l60, host)?;
            l61 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l61, 32u32)?;
            'blk_7: {
                if ops::i64_le_u(s_i64_0, l2) != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l61, 32u32)?;
            'blk_8: {
                if ops::i64_ne(s_i64_0, l3) != 0 {
                    l62 = l25;
                    l63 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l64 = s_i32_0;
                    vm.memory_copy(0, 0, l64, l62, 28i32, host)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    l66 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l67 = s_i32_0;
                    vm.memory_copy(0, 0, l67, l65, 28i32, host)?;
                    ops::i32_store(vm, 0, l67, 20u32, l66)?;
                    l25 = l67;
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    l71 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
                    l73 = s_i32_1;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 7954874742192759909i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 6998715245723410804i64)?;
                    ops::i32_store8(vm, 0, l73, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l73, 41u32, 32i32)?;
                    l74 = l73;
                    s_i64_1 = ops::i64_load(vm, 0, l61, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l61, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                    l75 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l76, 16u32, 2334382385932429600i64)?;
                    l77 = l76;
                    l78 = l4;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 7956018251336807200i64)?;
                    ops::i32_store8(vm, 0, l79, 24u32, 103i32)?;
                    ops::i32_store8(vm, 0, l79, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l79, 26u32, 97i32)?;
                    ops::i32_store8(vm, 0, l79, 27u32, 116i32)?;
                    ops::i32_store8(vm, 0, l79, 28u32, 32i32)?;
                    l80 = l79;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
                    l81 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                    l82 = s_i32_1;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l82, 16u32, 8386658464824633376i64)?;
                    ops::i64_store(vm, 0, l82, 24u32, 7887329548069528677i64)?;
                    ops::i32_store8(vm, 0, l82, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l82, 33u32, 32i32)?;
                    l83 = l82;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l3, host)?;
                    l84 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
                    l85 = s_i32_1;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l85, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l85, 24u32, 99i32)?;
                    ops::i32_store8(vm, 0, l85, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l85, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l85, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l85, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l85, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l85, 30u32, 32i32)?;
                    l86 = l85;
                    s_i64_1 = ops::i64_load(vm, 0, l61, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                    l87 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                    l88 = s_i32_1;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l88, 16u32, 41i32)?;
                    l89 = l88;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 60i32, host)?;
                    vm.deduct_1(host)?;
                    l90 = s_i32_1;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l90, 16u32, l74)?;
                    ops::i32_store(vm, 0, l90, 20u32, l75)?;
                    ops::i32_store(vm, 0, l90, 24u32, l77)?;
                    ops::i32_store(vm, 0, l90, 28u32, l78)?;
                    ops::i32_store(vm, 0, l90, 32u32, l80)?;
                    ops::i32_store(vm, 0, l90, 36u32, l81)?;
                    ops::i32_store(vm, 0, l90, 40u32, l83)?;
                    ops::i32_store(vm, 0, l90, 44u32, l84)?;
                    ops::i32_store(vm, 0, l90, 48u32, l86)?;
                    ops::i32_store(vm, 0, l90, 52u32, l87)?;
                    ops::i32_store(vm, 0, l90, 56u32, l89)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l72, l90, host)?;
                    l91 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store8(vm, 0, l92, 0u32, l68)?;
                    ops::i32_store(vm, 0, l92, 4u32, l70)?;
                    ops::i32_store(vm, 0, l92, 8u32, l71)?;
                    ops::i32_store(vm, 0, l92, 12u32, l91)?;
                    l93 = l92;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l93);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l36, 1i64, host)?;
            l36 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, l25, l7, host)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l95 = s_i32_0;
                    l96 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l97 = s_i32_0;
                    vm.memory_copy(0, 0, l97, l95, 28i32, host)?;
                    ops::i32_store(vm, 0, l97, 8u32, l96)?;
                    l98 = l97;
                    l99 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l100 = s_i32_0;
                    vm.memory_copy(0, 0, l100, l98, 28i32, host)?;
                    ops::i32_store(vm, 0, l100, 20u32, l99)?;
                    l25 = l100;
                    l101 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    l103 = l102;
                    l104 = l25;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 12u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store8(vm, 0, l106, 0u32, l101)?;
                    ops::i32_store(vm, 0, l106, 4u32, l103)?;
                    ops::i32_store(vm, 0, l106, 8u32, l104)?;
                    ops::i32_store(vm, 0, l106, 12u32, l105)?;
                    l107 = l106;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l107);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
            l108 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l108, host)?;
            l109 = s_i32_1;
            l110 = l108;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l111 = s_i32_1;
            ops::i32_store8(vm, 0, l111, 0u32, l109)?;
            ops::i32_store(vm, 0, l111, 4u32, l110)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l35, l111, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
            l25 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l112 = l25;
    l113 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l114 = s_i32_0;
    vm.memory_copy(0, 0, l114, l112, 28i32, host)?;
    ops::i32_store(vm, 0, l114, 8u32, l113)?;
    l115 = l114;
    l116 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l117 = s_i32_0;
    vm.memory_copy(0, 0, l117, l115, 28i32, host)?;
    ops::i32_store(vm, 0, l117, 20u32, l116)?;
    l25 = l117;
    'blk_10: {
        if ops::i64_eq(l36, 0i64) != 0 {
            l118 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            l120 = l119;
            l121 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l123 = s_i32_1;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l123, 16u32, 7234316393936875081i64)?;
            ops::i32_store8(vm, 0, l123, 24u32, 32i32)?;
            l124 = l123;
            l125 = l4;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l126 = s_i32_1;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l126, 16u32, 7956018251336807200i64)?;
            ops::i32_store8(vm, 0, l126, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l126, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l126, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l126, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l126, 28u32, 32i32)?;
            l127 = l126;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            l128 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l129 = s_i32_1;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l129, 16u32, 8026294645429726496i64)?;
            ops::i64_store(vm, 0, l129, 24u32, 8386019639727060078i64)?;
            ops::i64_store(vm, 0, l129, 32u32, 8007528176368839712i64)?;
            ops::i64_store(vm, 0, l129, 40u32, 7310575247904761198i64)?;
            ops::i32_store8(vm, 0, l129, 48u32, 109i32)?;
            ops::i32_store8(vm, 0, l129, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l129, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l129, 51u32, 116i32)?;
            l130 = l129;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l131 = s_i32_1;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l131, 16u32, l124)?;
            ops::i32_store(vm, 0, l131, 20u32, l125)?;
            ops::i32_store(vm, 0, l131, 24u32, l127)?;
            ops::i32_store(vm, 0, l131, 28u32, l128)?;
            ops::i32_store(vm, 0, l131, 32u32, l130)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l122, l131, host)?;
            l132 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store8(vm, 0, l133, 0u32, l118)?;
            ops::i32_store(vm, 0, l133, 4u32, l120)?;
            ops::i32_store(vm, 0, l133, 8u32, l121)?;
            ops::i32_store(vm, 0, l133, 12u32, l132)?;
            l134 = l133;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l134);
        } else {
        }
    }
    l135 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l35, host)?;
    l136 = s_i32_0;
    l137 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    l139 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l140 = s_i32_0;
    ops::i32_store8(vm, 0, l140, 0u32, l135)?;
    ops::i32_store(vm, 0, l140, 4u32, l136)?;
    ops::i32_store(vm, 0, l140, 8u32, l137)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l140, 12u32, l139)?;
    l141 = l140;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l141);
    }

    #[inline(never)]
    pub fn f_2187ad2bf39a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, l3, l4, l5, l6, l7, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l10)?;
            ops::i32_store(vm, 0, l15, 4u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l13)?;
            ops::i32_store(vm, 0, l15, 12u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l16);
        } else {
        }
    }
    l17 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store8(vm, 0, l22, 0u32, l17)?;
    ops::i32_store(vm, 0, l22, 4u32, l18)?;
    ops::i32_store(vm, 0, l22, 8u32, l19)?;
    ops::i32_store(vm, 0, l22, 12u32, l21)?;
    l23 = l22;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_55c56528daf3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l27: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l6 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l7, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l7, 19u32, 115i32)?;
            ops::i32_store8(vm, 0, l7, 20u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_3: {
                        if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                                    l8 = s_i32_1;
                                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                                    ops::i32_store(vm, 0, l8, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l8, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l8, 16u32, 118i32)?;
                                    ops::i32_store8(vm, 0, l8, 17u32, 47i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l8, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l9 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l9, 24u32)?;
                            s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
                            'blk_6: {
                                if ops::i64_ne(s_i64_0, s_i64_1) != 0 {
                                    l10 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l11 = s_i32_0;
                                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                                    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                                    l12 = l11;
                                    l13 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l14 = s_i32_0;
                                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                    l15 = s_i32_1;
                                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                                    ops::i32_store(vm, 0, l15, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l15, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l15, 16u32, 7234316346693023813i64)?;
                                    ops::i32_store8(vm, 0, l15, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l15, 25u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l15, 26u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l15, 27u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l15, 28u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l15, 29u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l15, 30u32, 110i32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                    l16 = s_i32_2;
                                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                    ops::i32_store(vm, 0, l16, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l16, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l16, 16u32, 8386105371570413669i64)?;
                                    ops::i32_store8(vm, 0, l16, 24u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l16, 25u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l16, 26u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l16, 27u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l16, 28u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l16, 29u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l16, 30u32, 32i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                    l17 = s_i32_2;
                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                    ops::i32_store(vm, 0, l17, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l17, 8u32, 15i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l17, 16u32, 7308604917384833140i64)?;
                                    ops::i32_store8(vm, 0, l17, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l17, 25u32, 108i32)?;
                                    ops::i32_store8(vm, 0, l17, 26u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l17, 27u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l17, 28u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l17, 29u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l17, 30u32, 97i32)?;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
                                    l18 = s_i32_3;
                                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                    ops::i32_store(vm, 0, l18, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l18, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l18, 16u32, 8391171955405299827i64)?;
                                    ops::i32_store8(vm, 0, l18, 24u32, 39i32)?;
                                    ops::i32_store8(vm, 0, l18, 25u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l18, 26u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l18, 27u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l18, 28u32, 32i32)?;
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_1, s_i32_2, host)?;
                                    l19 = s_i32_1;
                                    s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
                                    s_i64_2 = ops::i64_load(vm, 0, l5, 32u32)?;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, s_i64_1, s_i64_2, host)?;
                                    l20 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                    l21 = s_i32_1;
                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                    ops::i32_store(vm, 0, l21, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l21, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l21, 16u32, l19)?;
                                    ops::i32_store(vm, 0, l21, 20u32, l20)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l14, l21, host)?;
                                    l22 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store8(vm, 0, l23, 0u32, l10)?;
                                    ops::i32_store(vm, 0, l23, 4u32, l12)?;
                                    ops::i32_store(vm, 0, l23, 8u32, l13)?;
                                    ops::i32_store(vm, 0, l23, 12u32, l22)?;
                                    l24 = l23;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
                                } else {
                                }
                            }
                            l25 = l0;
                            l26 = l1;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                            l27 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l28 = s_i32_0;
                            vm.memory_copy(0, 0, l28, l26, 28i32, host)?;
                            ops::i64_store(vm, 0, l28, 0u32, l27)?;
                            l29 = l28;
                            l30 = 0i32;
                            l31 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, 0i64, 0i64, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            l34 = l33;
                            s_i64_0 = ops::i64_load(vm, 0, l5, 32u32)?;
                            l35 = s_i64_0;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            let __t0 = l25;
                            let __t1 = l29;
                            let __t2 = l30;
                            let __t3 = l31;
                            let __t4 = l32;
                            let __t5 = l34;
                            let __t6 = l35;
                            return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(c_map, 11usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                    l36 = s_i32_1;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l36, 16u32, 118i32)?;
                    ops::i32_store8(vm, 0, l36, 17u32, 47i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l36, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_2 = ops::i32_load8_u(vm, 0, l1, 25u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l4, s_i32_2, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            l39 = l38;
                            l40 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l42 = s_i32_1;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l42, 16u32, 8223683306486719822i64)?;
                            ops::i64_store(vm, 0, l42, 24u32, 7214878127937582447i64)?;
                            ops::i64_store(vm, 0, l42, 32u32, 7598805615169528677i64)?;
                            ops::i32_store8(vm, 0, l42, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l42, 41u32, 110i32)?;
                            ops::i32_store8(vm, 0, l42, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l42, 43u32, 39i32)?;
                            l43 = l42;
                            l44 = l6;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
                            l45 = s_i32_1;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l45, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l45, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l45, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l45, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l45, 20u32, 32i32)?;
                            l46 = l45;
                            s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l5, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, s_i64_1, s_i64_2, host)?;
                            l47 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                            l48 = s_i32_1;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 23i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 23i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l48, 16u32, 7305437230073736480i64)?;
                            ops::i64_store(vm, 0, l48, 24u32, 7311709883545579552i64)?;
                            ops::i32_store8(vm, 0, l48, 32u32, 100i32)?;
                            ops::i32_store8(vm, 0, l48, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l48, 34u32, 119i32)?;
                            ops::i32_store8(vm, 0, l48, 35u32, 105i32)?;
                            ops::i32_store8(vm, 0, l48, 36u32, 116i32)?;
                            ops::i32_store8(vm, 0, l48, 37u32, 104i32)?;
                            ops::i32_store8(vm, 0, l48, 38u32, 32i32)?;
                            vm.deduct_1(host)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                            l49 = s_i32_2;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 23i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 23i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l49, 16u32, 2316948572428264231i64)?;
                            ops::i64_store(vm, 0, l49, 24u32, 6998705302874058345i64)?;
                            ops::i32_store8(vm, 0, l49, 32u32, 32i32)?;
                            ops::i32_store8(vm, 0, l49, 33u32, 98i32)?;
                            ops::i32_store8(vm, 0, l49, 34u32, 108i32)?;
                            ops::i32_store8(vm, 0, l49, 35u32, 111i32)?;
                            ops::i32_store8(vm, 0, l49, 36u32, 99i32)?;
                            ops::i32_store8(vm, 0, l49, 37u32, 107i32)?;
                            ops::i32_store8(vm, 0, l49, 38u32, 32i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                            l50 = s_i32_3;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 14i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 14i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l50, 16u32, 2819364917393651496i64)?;
                            ops::i32_store8(vm, 0, l50, 24u32, 99i32)?;
                            ops::i32_store8(vm, 0, l50, 25u32, 111i32)?;
                            ops::i32_store8(vm, 0, l50, 26u32, 110i32)?;
                            ops::i32_store8(vm, 0, l50, 27u32, 115i32)?;
                            ops::i32_store8(vm, 0, l50, 28u32, 116i32)?;
                            ops::i32_store8(vm, 0, l50, 29u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l49, l50, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l48, s_i32_2, host)?;
                            l51 = s_i32_1;
                            l52 = l6;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
                            l53 = s_i32_1;
                            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                            ops::i32_store(vm, 0, l53, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l53, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l53, 16u32, 32i32)?;
                            ops::i32_store8(vm, 0, l53, 17u32, 46i32)?;
                            ops::i32_store8(vm, 0, l53, 18u32, 46i32)?;
                            ops::i32_store8(vm, 0, l53, 19u32, 46i32)?;
                            ops::i32_store8(vm, 0, l53, 20u32, 39i32)?;
                            ops::i32_store8(vm, 0, l53, 21u32, 41i32)?;
                            l54 = l53;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l55 = s_i32_1;
                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                            ops::i32_store(vm, 0, l55, 4u32, 7i32)?;
                            ops::i32_store(vm, 0, l55, 8u32, 7i32)?;
                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l55, 16u32, l43)?;
                            ops::i32_store(vm, 0, l55, 20u32, l44)?;
                            ops::i32_store(vm, 0, l55, 24u32, l46)?;
                            ops::i32_store(vm, 0, l55, 28u32, l47)?;
                            ops::i32_store(vm, 0, l55, 32u32, l51)?;
                            ops::i32_store(vm, 0, l55, 36u32, l52)?;
                            ops::i32_store(vm, 0, l55, 40u32, l54)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l41, l55, host)?;
                            l56 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store8(vm, 0, l57, 0u32, l37)?;
                            ops::i32_store(vm, 0, l57, 4u32, l39)?;
                            ops::i32_store(vm, 0, l57, 8u32, l40)?;
                            ops::i32_store(vm, 0, l57, 12u32, l56)?;
                            l58 = l57;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l1, l2, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 24u32)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l62 = l59;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l61, 0u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
    l63 = s_i32_2;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 25i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 25i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l63, 16u32, 8007510562770547809i64)?;
    ops::i64_store(vm, 0, l63, 24u32, 2336070161932623974i64)?;
    ops::i64_store(vm, 0, l63, 32u32, 7954884599331517555i64)?;
    ops::i32_store8(vm, 0, l63, 40u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l0, s_i64_1, l63, host)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l65 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l61;
            s_i64_0 = ops::i64_load(vm, 0, l64, 24u32)?;
            l69 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l70 = s_i32_0;
            vm.memory_copy(0, 0, l70, l68, 28i32, host)?;
            ops::i64_store(vm, 0, l70, 0u32, l69)?;
            l71 = l70;
            s_i32_0 = ops::i32_load(vm, 0, l64, 32u32)?;
            l72 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l65)?;
            ops::i32_store(vm, 0, l73, 4u32, l67)?;
            ops::i32_store(vm, 0, l73, 8u32, l71)?;
            ops::i32_store(vm, 0, l73, 12u32, l72)?;
            l74 = l73;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l74));
        } else {
        }
    }
    l75 = 1i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
    l76 = s_i32_0;
    l77 = l61;
    s_i64_0 = ops::i64_load(vm, 0, l64, 24u32)?;
    l78 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l79 = s_i32_0;
    vm.memory_copy(0, 0, l79, l77, 28i32, host)?;
    ops::i64_store(vm, 0, l79, 0u32, l78)?;
    l80 = l79;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l83 = s_i32_0;
    ops::i32_store8(vm, 0, l83, 0u32, l75)?;
    ops::i32_store(vm, 0, l83, 4u32, l76)?;
    ops::i32_store(vm, 0, l83, 8u32, l80)?;
    ops::i32_store(vm, 0, l83, 12u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l84));
    }

    #[inline(never)]
    pub fn f_55c56528daf3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_55c56528daf3_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9a96fc3e1463(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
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
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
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
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    let mut s_i64_6: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
    l9 = s_i32_4;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 7021782659263523111i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l9, 25u32, 99i32)?;
    ops::i32_store8(vm, 0, l9, 26u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l3, l4, l9, l5, l6, l7, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l13 = s_i32_0;
    l14 = l2;
    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
    l15 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, l14)?;
    ops::i32_store(vm, 0, l16, 4u32, l15)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l13, l16, host)?;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_2;
            }
            s_i64_1 = ops::i64_load(vm, 0, l12, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l3, 0i32, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l12, 0u32)?;
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l3, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, s_i64_2, 0i32, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    l22 = l12;
                    s_i64_0 = ops::i64_load(vm, 0, l18, 16u32)?;
                    l23 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l24 = s_i32_0;
                    vm.memory_copy(0, 0, l24, l22, 28i32, host)?;
                    ops::i64_store(vm, 0, l24, 0u32, l23)?;
                    l25 = l24;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 24u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l19)?;
                    ops::i32_store(vm, 0, l27, 4u32, l21)?;
                    ops::i32_store(vm, 0, l27, 8u32, l25)?;
                    ops::i32_store(vm, 0, l27, 12u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l28);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
            l29 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l17, 16u32)?;
            l30 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 16u32)?;
            l31 = s_i32_0;
            l32 = l12;
            s_i64_1 = ops::i64_load(vm, 0, l18, 16u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_1, 1i64, host)?;
            l33 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l34 = s_i32_1;
            vm.memory_copy(0, 0, l34, l32, 28i32, host)?;
            ops::i64_store(vm, 0, l34, 0u32, l33)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l34, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, s_i32_1, l7, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l31, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l35, 12u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l36)?;
                    ops::i32_store(vm, 0, l41, 4u32, l38)?;
                    ops::i32_store(vm, 0, l41, 8u32, l39)?;
                    ops::i32_store(vm, 0, l41, 12u32, l40)?;
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l42);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l35, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, l31, host)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l43 = s_i32_4;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 7070694735780537639i64)?;
            ops::i32_store8(vm, 0, l43, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l43, 25u32, 97i32)?;
            ops::i32_store8(vm, 0, l43, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l43, 27u32, 99i32)?;
            ops::i32_store8(vm, 0, l43, 28u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, l3, l4, l43, l29, l30, l7, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l45 = l44;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
            l46 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
            l47 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l48 = s_i32_1;
            ops::i32_store(vm, 0, l48, 0u32, l46)?;
            ops::i32_store(vm, 0, l48, 4u32, l47)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l13, l48, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l12 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l12, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l3, 0i32, host)?;
    l49 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 16u32, l51)?;
    l50 = l52;
    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l12, 0u32)?;
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l3, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, s_i64_2, 0i32, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l54 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    l57 = l12;
                    s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
                    l58 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l59 = s_i32_0;
                    vm.memory_copy(0, 0, l59, l57, 28i32, host)?;
                    ops::i64_store(vm, 0, l59, 0u32, l58)?;
                    l60 = l59;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 24u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l54)?;
                    ops::i32_store(vm, 0, l62, 4u32, l56)?;
                    ops::i32_store(vm, 0, l62, 8u32, l60)?;
                    ops::i32_store(vm, 0, l62, 12u32, l61)?;
                    l63 = l62;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l63);
                } else {
                }
            }
            l64 = l12;
            s_i64_1 = ops::i64_load(vm, 0, l53, 16u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_1, 1i64, host)?;
            l65 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l66 = s_i32_1;
            vm.memory_copy(0, 0, l66, l64, 28i32, host)?;
            ops::i64_store(vm, 0, l66, 0u32, l65)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l67 = s_i32_4;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l67, 16u32, 7070694731653342503i64)?;
            ops::i32_store8(vm, 0, l67, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l67, 25u32, 97i32)?;
            ops::i32_store8(vm, 0, l67, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l67, 27u32, 99i32)?;
            ops::i32_store8(vm, 0, l67, 28u32, 104i32)?;
            s_i64_5 = ops::i64_load(vm, 0, l49, 8u32)?;
            s_i64_6 = ops::i64_load(vm, 0, l49, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, l66, l3, l4, l67, s_i64_5, s_i64_6, l7, host)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l69 = l68;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l69);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
            l12 = s_i32_0;
        } else {
        }
    }
    l70 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l13, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l50, host)?;
    l71 = s_i32_0;
    l72 = l12;
    l73 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l74 = s_i32_0;
    vm.memory_copy(0, 0, l74, l72, 28i32, host)?;
    ops::i32_store8(vm, 0, l74, 24u32, l73)?;
    l75 = l74;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store8(vm, 0, l78, 0u32, l70)?;
    ops::i32_store(vm, 0, l78, 4u32, l71)?;
    ops::i32_store(vm, 0, l78, 8u32, l75)?;
    ops::i32_store(vm, 0, l78, 12u32, l77)?;
    l79 = l78;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l79);
    }

    #[inline(never)]
    pub fn f_dbd6b4ac6e72(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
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
    let mut l93: i64 = 0i64;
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
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l5, host)?;
    l10 = s_i32_0;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l11 = s_i32_5;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 102i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
    l12 = s_i32_6;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l12, 16u32, 7021782716289214580i64)?;
    ops::i32_store8(vm, 0, l12, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l12, 25u32, 99i32)?;
    ops::i32_store8(vm, 0, l12, 26u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 3usize, l0, l10, l5, l6, l4, l11, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l3, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l14)?;
            ops::i32_store(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l17)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l21 = s_i32_0;
    l22 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l23, 16u32, l22)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l25 = s_i32_0;
    vm.memory_copy(0, 0, l25, l21, 28i32, host)?;
    ops::i32_store(vm, 0, l25, 20u32, l24)?;
    l10 = l25;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l10, l7, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l3, host)?;
            l30 = s_i32_0;
            l31 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l32 = s_i32_0;
            vm.memory_copy(0, 0, l32, l30, 28i32, host)?;
            ops::i32_store(vm, 0, l32, 20u32, l31)?;
            l33 = l32;
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l27)?;
            ops::i32_store(vm, 0, l35, 4u32, l29)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l36);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
    l37 = s_i32_0;
    l38 = l2;
    s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
    l39 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l40 = s_i32_1;
    ops::i32_store(vm, 0, l40, 0u32, l38)?;
    ops::i32_store(vm, 0, l40, 4u32, l39)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l37, l40, host)?;
    l41 = 0i32;
    l42 = 1i32;
    l43 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_3;
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 9usize, l0, s_i64_1, 0i64, 0i32, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 0i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
                    s_i32_0 = ops::i64_eq(s_i64_0, l5);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, s_i64_1, 0i64, 0i32, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            l48 = l47;
                            l49 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l45, 16u32)?;
                            l50 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l51 = s_i32_0;
                            vm.memory_copy(0, 0, l51, l49, 28i32, host)?;
                            ops::i64_store(vm, 0, l51, 0u32, l50)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l51, l3, host)?;
                            l52 = s_i32_0;
                            l53 = l9;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l54 = s_i32_0;
                            vm.memory_copy(0, 0, l54, l52, 28i32, host)?;
                            ops::i32_store(vm, 0, l54, 20u32, l53)?;
                            l55 = l54;
                            s_i32_0 = ops::i32_load(vm, 0, l45, 24u32)?;
                            l56 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store8(vm, 0, l57, 0u32, l46)?;
                            ops::i32_store(vm, 0, l57, 4u32, l48)?;
                            ops::i32_store(vm, 0, l57, 8u32, l55)?;
                            ops::i32_store(vm, 0, l57, 12u32, l56)?;
                            l58 = l57;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l58);
                        } else {
                        }
                    }
                    l59 = l10;
                    s_i64_0 = ops::i64_load(vm, 0, l45, 16u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, s_i64_0, 1i64, host)?;
                    l60 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l61 = s_i32_0;
                    vm.memory_copy(0, 0, l61, l59, 28i32, host)?;
                    ops::i64_store(vm, 0, l61, 0u32, l60)?;
                    l10 = l61;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
                            l62 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l10, l5, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, l7, host)?;
                            l63 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l64 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                    l66 = l65;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l3, host)?;
                                    l67 = s_i32_0;
                                    l68 = l9;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l69 = s_i32_0;
                                    vm.memory_copy(0, 0, l69, l67, 28i32, host)?;
                                    ops::i32_store(vm, 0, l69, 20u32, l68)?;
                                    l70 = l69;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                                    l71 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store8(vm, 0, l72, 0u32, l64)?;
                                    ops::i32_store(vm, 0, l72, 4u32, l66)?;
                                    ops::i32_store(vm, 0, l72, 8u32, l70)?;
                                    ops::i32_store(vm, 0, l72, 12u32, l71)?;
                                    l73 = l72;
                                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                                    return Ok(l73);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l63, 8u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, l62, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, l7, host)?;
                            l74 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l75 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                    l77 = l76;
                                    s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l3, host)?;
                                    l78 = s_i32_0;
                                    l79 = l9;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l80 = s_i32_0;
                                    vm.memory_copy(0, 0, l80, l78, 28i32, host)?;
                                    ops::i32_store(vm, 0, l80, 20u32, l79)?;
                                    l81 = l80;
                                    s_i32_0 = ops::i32_load(vm, 0, l74, 12u32)?;
                                    l82 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store8(vm, 0, l83, 0u32, l75)?;
                                    ops::i32_store(vm, 0, l83, 4u32, l77)?;
                                    ops::i32_store(vm, 0, l83, 8u32, l81)?;
                                    ops::i32_store(vm, 0, l83, 12u32, l82)?;
                                    l84 = l83;
                                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                                    return Ok(l84);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l63, 4u32)?;
                            l85 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l74, 4u32)?;
                            l86 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l87 = s_i32_1;
                            ops::i32_store(vm, 0, l87, 0u32, l85)?;
                            ops::i32_store(vm, 0, l87, 4u32, l86)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l37, l87, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l43, 1i64, host)?;
                            l43 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
                            l10 = s_i32_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    l41 = 1i32;
                    break 'blk_3;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l10, 20u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 14usize, l0, s_i64_1, l5, l4, s_i32_4, 0i32, host)?;
            l88 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l89 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    l91 = l90;
                    l92 = l10;
                    s_i64_0 = ops::i64_load(vm, 0, l88, 8u32)?;
                    l93 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l94 = s_i32_0;
                    vm.memory_copy(0, 0, l94, l92, 28i32, host)?;
                    ops::i64_store(vm, 0, l94, 0u32, l93)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l94, l3, host)?;
                    l95 = s_i32_0;
                    l96 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l97 = s_i32_0;
                    vm.memory_copy(0, 0, l97, l95, 28i32, host)?;
                    ops::i32_store(vm, 0, l97, 20u32, l96)?;
                    l98 = l97;
                    s_i32_0 = ops::i32_load(vm, 0, l88, 16u32)?;
                    l99 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store8(vm, 0, l100, 0u32, l89)?;
                    ops::i32_store(vm, 0, l100, 4u32, l91)?;
                    ops::i32_store(vm, 0, l100, 8u32, l98)?;
                    ops::i32_store(vm, 0, l100, 12u32, l99)?;
                    l101 = l100;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l101);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 1u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    'blk_13: {
                        if ops::i64_ne(l43, 1i64) != 0 {
                            l102 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                            l104 = l103;
                            l105 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l88, 8u32)?;
                            l106 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l107 = s_i32_0;
                            vm.memory_copy(0, 0, l107, l105, 28i32, host)?;
                            ops::i64_store(vm, 0, l107, 0u32, l106)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l107, l3, host)?;
                            l108 = s_i32_0;
                            l109 = l9;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l110 = s_i32_0;
                            vm.memory_copy(0, 0, l110, l108, 28i32, host)?;
                            ops::i32_store(vm, 0, l110, 20u32, l109)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l113 = s_i32_1;
                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                            ops::i32_store(vm, 0, l113, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l113, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l113, 16u32, 2819364891623452233i64)?;
                            ops::i64_store(vm, 0, l113, 24u32, 7526756837604419177i64)?;
                            ops::i32_store8(vm, 0, l113, 32u32, 32i32)?;
                            ops::i32_store8(vm, 0, l113, 33u32, 39i32)?;
                            ops::i32_store8(vm, 0, l113, 34u32, 101i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                            l114 = s_i32_2;
                            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                            ops::i32_store(vm, 0, l114, 4u32, 17i32)?;
                            ops::i32_store(vm, 0, l114, 8u32, 17i32)?;
                            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l114, 16u32, 7022364300914616684i64)?;
                            ops::i64_store(vm, 0, l114, 24u32, 8386019609746699378i64)?;
                            ops::i32_store8(vm, 0, l114, 32u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l113, l114, host)?;
                            l115 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l5, l6, host)?;
                            l116 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                            l117 = s_i32_1;
                            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                            ops::i32_store(vm, 0, l117, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l117, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l117, 16u32, 7310021098310300192i64)?;
                            ops::i64_store(vm, 0, l117, 24u32, 7810692148988289139i64)?;
                            ops::i64_store(vm, 0, l117, 32u32, 7953764182684820851i64)?;
                            ops::i32_store8(vm, 0, l117, 40u32, 99i32)?;
                            ops::i32_store8(vm, 0, l117, 41u32, 104i32)?;
                            l118 = l117;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l119 = s_i32_1;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l119, 16u32, l115)?;
                            ops::i32_store(vm, 0, l119, 20u32, l116)?;
                            ops::i32_store(vm, 0, l119, 24u32, l118)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l112, l119, host)?;
                            l120 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store8(vm, 0, l121, 0u32, l102)?;
                            ops::i32_store(vm, 0, l121, 4u32, l104)?;
                            ops::i32_store(vm, 0, l121, 8u32, l111)?;
                            ops::i32_store(vm, 0, l121, 12u32, l120)?;
                            l122 = l121;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l122);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 1u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l88, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 19usize, l10, s_i64_1, 0i32, host)?;
                        } else {
                            l123 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l88, 8u32)?;
                            l124 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l125 = s_i32_0;
                            vm.memory_copy(0, 0, l125, l123, 28i32, host)?;
                            ops::i64_store(vm, 0, l125, 0u32, l124)?;
                            s_i32_0 = l125;
                        }
                    }
                    l10 = s_i32_0;
                    l42 = 0i32;
                    break 'blk_3;
                } else {
                }
            }
            l126 = l10;
            s_i64_0 = ops::i64_load(vm, 0, l88, 8u32)?;
            l127 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l128 = s_i32_0;
            vm.memory_copy(0, 0, l128, l126, 28i32, host)?;
            ops::i64_store(vm, 0, l128, 0u32, l127)?;
            l10 = l128;
            'blk_15: {
                if ops::i64_gt_u(l43, 1i64) != 0 {
                    s_i32_0 = ops::i32_eqz(l41);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    l129 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l130 = s_i32_0;
                    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                    l131 = l130;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l3, host)?;
                    l132 = s_i32_0;
                    l133 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l134 = s_i32_0;
                    vm.memory_copy(0, 0, l134, l132, 28i32, host)?;
                    ops::i32_store(vm, 0, l134, 20u32, l133)?;
                    l135 = l134;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l137 = s_i32_1;
                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                    ops::i32_store(vm, 0, l137, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l137, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l137, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l137, 24u32, 2316932079719622432i64)?;
                    ops::i32_store8(vm, 0, l137, 32u32, 98i32)?;
                    ops::i32_store8(vm, 0, l137, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l137, 34u32, 102i32)?;
                    ops::i32_store8(vm, 0, l137, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l137, 36u32, 114i32)?;
                    ops::i32_store8(vm, 0, l137, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l137, 38u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l138 = s_i32_2;
                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                    ops::i32_store(vm, 0, l138, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l138, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l138, 16u32, 8242185917904611686i64)?;
                    ops::i64_store(vm, 0, l138, 24u32, 8387498147842322017i64)?;
                    ops::i32_store8(vm, 0, l138, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l138, 33u32, 114i32)?;
                    ops::i32_store8(vm, 0, l138, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l138, 35u32, 39i32)?;
                    ops::i32_store8(vm, 0, l138, 36u32, 101i32)?;
                    ops::i32_store8(vm, 0, l138, 37u32, 108i32)?;
                    ops::i32_store8(vm, 0, l138, 38u32, 105i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l137, l138, host)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l139 = s_i32_2;
                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                    ops::i32_store(vm, 0, l139, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l139, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l139, 16u32, 7955925875308898150i64)?;
                    ops::i64_store(vm, 0, l139, 24u32, 7379472484517439852i64)?;
                    ops::i32_store8(vm, 0, l139, 32u32, 39i32)?;
                    ops::i32_store8(vm, 0, l139, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l139, 34u32, 115i32)?;
                    ops::i32_store8(vm, 0, l139, 35u32, 116i32)?;
                    ops::i32_store8(vm, 0, l139, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l139, 37u32, 114i32)?;
                    ops::i32_store8(vm, 0, l139, 38u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
                    l140 = s_i32_3;
                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                    ops::i32_store(vm, 0, l140, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l140, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l140, 16u32, 105i32)?;
                    ops::i32_store8(vm, 0, l140, 17u32, 110i32)?;
                    ops::i32_store8(vm, 0, l140, 18u32, 103i32)?;
                    ops::i32_store8(vm, 0, l140, 19u32, 32i32)?;
                    ops::i32_store8(vm, 0, l140, 20u32, 97i32)?;
                    ops::i32_store8(vm, 0, l140, 21u32, 116i32)?;
                    ops::i32_store8(vm, 0, l140, 22u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l139, l140, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_1, s_i32_2, host)?;
                    l141 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l5, l6, host)?;
                    l142 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l143 = s_i32_1;
                    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                    ops::i32_store(vm, 0, l143, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l143, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l143, 16u32, l141)?;
                    ops::i32_store(vm, 0, l143, 20u32, l142)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l136, l143, host)?;
                    l144 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store8(vm, 0, l145, 0u32, l129)?;
                    ops::i32_store(vm, 0, l145, 4u32, l131)?;
                    ops::i32_store(vm, 0, l145, 8u32, l135)?;
                    ops::i32_store(vm, 0, l145, 12u32, l144)?;
                    l146 = l145;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l146);
                } else {
                }
            }
            break 'blk_3;
            break 'blk_4;
        }
    }
    l147 = l10;
    l148 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l149 = s_i32_0;
    vm.memory_copy(0, 0, l149, l147, 28i32, host)?;
    ops::i32_store(vm, 0, l149, 20u32, l148)?;
    l10 = l149;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l151 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l152 = s_i32_0;
    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
    ops::i32_store(vm, 0, l152, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l152, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l152, 16u32, l151)?;
    l150 = l152;
    'blk_17: {
        if l42 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l10, l7, host)?;
            l153 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l154 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    l156 = l155;
                    s_i32_0 = ops::i32_load(vm, 0, l153, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l3, host)?;
                    l157 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l153, 12u32)?;
                    l158 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l159 = s_i32_0;
                    ops::i32_store8(vm, 0, l159, 0u32, l154)?;
                    ops::i32_store(vm, 0, l159, 4u32, l156)?;
                    ops::i32_store(vm, 0, l159, 8u32, l157)?;
                    ops::i32_store(vm, 0, l159, 12u32, l158)?;
                    l160 = l159;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l160);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l153, 8u32)?;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l161 = s_i32_5;
            ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
            ops::i32_store(vm, 0, l161, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l161, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l161, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l161, 17u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 20usize, l0, s_i32_1, l5, l6, l4, l161, host)?;
            l162 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l162, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l163 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    l165 = l164;
                    s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l3, host)?;
                    l166 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l162, 8u32)?;
                    l167 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store8(vm, 0, l168, 0u32, l163)?;
                    ops::i32_store(vm, 0, l168, 4u32, l165)?;
                    ops::i32_store(vm, 0, l168, 8u32, l166)?;
                    ops::i32_store(vm, 0, l168, 12u32, l167)?;
                    l169 = l168;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l169);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
            l150 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
            l10 = s_i32_0;
        } else {
        }
    }
    l170 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l37, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, s_i32_0, l150, host)?;
    l171 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l3, host)?;
    l172 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l173 = s_i32_0;
    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
    l174 = l173;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l175 = s_i32_0;
    ops::i32_store8(vm, 0, l175, 0u32, l170)?;
    ops::i32_store(vm, 0, l175, 4u32, l171)?;
    ops::i32_store(vm, 0, l175, 8u32, l172)?;
    ops::i32_store(vm, 0, l175, 12u32, l174)?;
    l176 = l175;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l176);
    }

    #[inline(never)]
    pub fn f_ce8be884cb8b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut l36: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l7, l2, l3, host)?;
    l8 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
    l9 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l10 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l11 = s_i64_0;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l3, host)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l12 = s_i32_5;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 102i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l13 = s_i32_6;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l13, 16u32, 8028075806769966947i64)?;
    ops::i32_store8(vm, 0, l13, 24u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, l3, l4, l11, l12, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l15)?;
            ops::i32_store(vm, 0, l20, 4u32, l17)?;
            ops::i32_store(vm, 0, l20, 8u32, l18)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, l5, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l23)?;
            ops::i32_store(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l26)?;
            ops::i32_store(vm, 0, l28, 12u32, l27)?;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
    l30 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l30, 0u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l31 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l9, 4i64, host)?;
    l32 = s_i64_0;
    'blk_3: {
        if ops::i64_eq(l10, 0i64) != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l30, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, l31, l32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l33 = l0;
            l34 = l30;
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l35 = s_i32_0;
            l36 = l9;
            l37 = l32;
            l38 = l3;
            l39 = l4;
            l40 = l5;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            let __t0 = l33;
            let __t1 = l34;
            let __t2 = l35;
            let __t3 = l36;
            let __t4 = l37;
            let __t5 = l38;
            let __t6 = l39;
            let __t7 = l40;
            return dispatch.tail_step_p_i32_i32_i32_i64_i64_i64_i64_i32_ret_i32(c_map, 11usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    l41 = l0;
    l42 = l30;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l43 = s_i32_0;
    vm.deduct_1(host)?;
    l44 = l7;
    l45 = l11;
    l46 = l3;
    l47 = l4;
    l48 = l5;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    let __t8 = l41;
    let __t9 = l42;
    let __t10 = l43;
    let __t11 = l44;
    let __t12 = l45;
    let __t13 = l46;
    let __t14 = l47;
    let __t15 = l48;
    return dispatch.tail_step_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 12usize, __t8, __t9, __t10, __t11, __t12, __t13, __t14, __t15);
    }

    #[inline(never)]
    pub fn f_ce8be884cb8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ce8be884cb8b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b802cb7d815e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l7, l2, l3, host)?;
    l8 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l3, host)?;
    s_i64_4 = ops::i64_load(vm, 0, l8, 16u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l9 = s_i32_5;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l9, 20u32, 101i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l10 = s_i32_6;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l10, 16u32, 8028075806769966947i64)?;
    ops::i32_store8(vm, 0, l10, 24u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, l3, l4, s_i64_4, l9, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l12)?;
            ops::i32_store(vm, 0, l17, 4u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, l5, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l20)?;
            ops::i32_store(vm, 0, l25, 4u32, l22)?;
            ops::i32_store(vm, 0, l25, 8u32, l23)?;
            ops::i32_store(vm, 0, l25, 12u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
    l27 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l27, 0u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l28 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_0, 4i64, host)?;
    l29 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    'blk_3: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l27, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, l28, l29, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_2 = ops::i64_load(vm, 0, l8, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l30 = s_i32_4;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 2316932049604736807i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 108i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 111i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l30, 26u32, 111i32)?;
            ops::i32_store8(vm, 0, l30, 27u32, 112i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, l27, s_i64_2, l29, l30, l3, l4, l5, host)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l32)?;
                    ops::i32_store(vm, 0, l37, 4u32, l34)?;
                    ops::i32_store(vm, 0, l37, 8u32, l35)?;
                    ops::i32_store(vm, 0, l37, 12u32, l36)?;
                    l38 = l37;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l38);
                } else {
                }
            }
            l39 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 16u32, l40)?;
            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l41, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
            l43 = s_i32_0;
            l44 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l45 = s_i32_0;
            vm.memory_copy(0, 0, l45, l43, 28i32, host)?;
            ops::i32_store8(vm, 0, l45, 24u32, l44)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l39)?;
            ops::i32_store(vm, 0, l49, 4u32, l42)?;
            ops::i32_store(vm, 0, l49, 8u32, l46)?;
            ops::i32_store(vm, 0, l49, 12u32, l48)?;
            l50 = l49;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l50);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l27, l3, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l8, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 14usize, l0, s_i32_1, l3, s_i64_3, l5, host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l53 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            l56 = l52;
            s_i32_0 = ops::i32_load(vm, 0, l51, 12u32)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store8(vm, 0, l58, 0u32, l53)?;
            ops::i32_store(vm, 0, l58, 4u32, l55)?;
            ops::i32_store(vm, 0, l58, 8u32, l56)?;
            ops::i32_store(vm, 0, l58, 12u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
    l60 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 14i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l61, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l61, 16u32, 2819364891623452233i64)?;
    ops::i32_store8(vm, 0, l61, 24u32, 119i32)?;
    ops::i32_store8(vm, 0, l61, 25u32, 104i32)?;
    ops::i32_store8(vm, 0, l61, 26u32, 105i32)?;
    ops::i32_store8(vm, 0, l61, 27u32, 108i32)?;
    ops::i32_store8(vm, 0, l61, 28u32, 101i32)?;
    ops::i32_store8(vm, 0, l61, 29u32, 39i32)?;
    s_i32_4 = ops::i32_load(vm, 0, l60, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 15usize, l61, l3, l4, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
    'blk_7: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            l66 = l52;
            l67 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store8(vm, 0, l68, 0u32, l63)?;
            ops::i32_store(vm, 0, l68, 4u32, l65)?;
            ops::i32_store(vm, 0, l68, 8u32, l66)?;
            ops::i32_store(vm, 0, l68, 12u32, l67)?;
            l69 = l68;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l69);
        } else {
        }
    }
    l70 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l71 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l72, 16u32, l71)?;
    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l72, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l60, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
    l73 = s_i32_0;
    l74 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
    l76 = l75;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store8(vm, 0, l77, 0u32, l70)?;
    ops::i32_store(vm, 0, l77, 4u32, l73)?;
    ops::i32_store(vm, 0, l77, 8u32, l74)?;
    ops::i32_store(vm, 0, l77, 12u32, l76)?;
    l78 = l77;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l78);
    }

    #[inline(never)]
    pub fn f_1a557f7b8864(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l7, l2, l3, host)?;
    l8 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
    l9 = s_i32_2;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 15i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 15i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 7360887791660852833i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 111i32)?;
    ops::i32_store8(vm, 0, l9, 25u32, 114i32)?;
    ops::i32_store8(vm, 0, l9, 26u32, 101i32)?;
    ops::i32_store8(vm, 0, l9, 27u32, 97i32)?;
    ops::i32_store8(vm, 0, l9, 28u32, 99i32)?;
    ops::i32_store8(vm, 0, l9, 29u32, 104i32)?;
    ops::i32_store8(vm, 0, l9, 30u32, 39i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
            l15 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l16 = s_i32_0;
            vm.memory_copy(0, 0, l16, l14, 28i32, host)?;
            ops::i64_store(vm, 0, l16, 0u32, l15)?;
            l17 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l11)?;
            ops::i32_store(vm, 0, l19, 4u32, l13)?;
            ops::i32_store(vm, 0, l19, 8u32, l17)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l20);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l10, 16u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l21 = s_i64_0;
    l22 = l1;
    s_i64_1 = ops::i64_load(vm, 0, l10, 16u32)?;
    l23 = s_i64_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l24 = s_i32_1;
    vm.memory_copy(0, 0, l24, l22, 28i32, host)?;
    ops::i64_store(vm, 0, l24, 0u32, l23)?;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l24, l21, host)?;
    s_i64_4 = ops::i64_load(vm, 0, l8, 16u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l25 = s_i32_5;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l25, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l25, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l25, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l25, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l25, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l25, 21u32, 99i32)?;
    ops::i32_store8(vm, 0, l25, 22u32, 104i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
    l26 = s_i32_6;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 21i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 21i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l26, 16u32, 7598807758542761827i64)?;
    ops::i64_store(vm, 0, l26, 24u32, 7310028807570746991i64)?;
    ops::i32_store8(vm, 0, l26, 32u32, 115i32)?;
    ops::i32_store8(vm, 0, l26, 33u32, 115i32)?;
    ops::i32_store8(vm, 0, l26, 34u32, 105i32)?;
    ops::i32_store8(vm, 0, l26, 35u32, 111i32)?;
    ops::i32_store8(vm, 0, l26, 36u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, l3, l4, s_i64_4, l25, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l28)?;
            ops::i32_store(vm, 0, l33, 4u32, l30)?;
            ops::i32_store(vm, 0, l33, 8u32, l31)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l34);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, s_i32_1, l5, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 12u32)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l36)?;
            ops::i32_store(vm, 0, l41, 4u32, l38)?;
            ops::i32_store(vm, 0, l41, 8u32, l39)?;
            ops::i32_store(vm, 0, l41, 12u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
    l43 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l43, 0u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l44 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, s_i64_0, 4i64, host)?;
    l45 = s_i64_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l46 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l47, 16u32, l46)?;
    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l47, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
    l48 = s_i32_0;
    vm.deduct_1(host)?;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    'blk_4: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l43, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, l44, l45, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_2 = ops::i64_load(vm, 0, l8, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l49 = s_i32_4;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 7521962890978354727i64)?;
            ops::i32_store8(vm, 0, l49, 24u32, 39i32)?;
            ops::i32_store8(vm, 0, l49, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l49, 26u32, 108i32)?;
            ops::i32_store8(vm, 0, l49, 27u32, 111i32)?;
            ops::i32_store8(vm, 0, l49, 28u32, 111i32)?;
            ops::i32_store8(vm, 0, l49, 29u32, 112i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 14usize, l0, l43, s_i64_2, l45, l49, l3, l4, l5, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l54 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l51)?;
                    ops::i32_store(vm, 0, l56, 4u32, l53)?;
                    ops::i32_store(vm, 0, l56, 8u32, l54)?;
                    ops::i32_store(vm, 0, l56, 12u32, l55)?;
                    l57 = l56;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l57);
                } else {
                }
            }
            l58 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l48, s_i32_1, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
            l60 = s_i32_0;
            l61 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l62 = s_i32_0;
            vm.memory_copy(0, 0, l62, l60, 28i32, host)?;
            ops::i32_store8(vm, 0, l62, 24u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store8(vm, 0, l66, 0u32, l58)?;
            ops::i32_store(vm, 0, l66, 4u32, l59)?;
            ops::i32_store(vm, 0, l66, 8u32, l63)?;
            ops::i32_store(vm, 0, l66, 12u32, l65)?;
            l67 = l66;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l67);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l43, l3, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l8, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 16usize, l0, s_i32_1, l3, s_i64_3, l5, host)?;
    l68 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l7, host)?;
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            l73 = l69;
            s_i32_0 = ops::i32_load(vm, 0, l68, 12u32)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l70)?;
            ops::i32_store(vm, 0, l75, 4u32, l72)?;
            ops::i32_store(vm, 0, l75, 8u32, l73)?;
            ops::i32_store(vm, 0, l75, 12u32, l74)?;
            l76 = l75;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l76);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
    l77 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 16i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 16i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l78, 16u32, 2819364891623452233i64)?;
    ops::i64_store(vm, 0, l78, 24u32, 2839628835022073702i64)?;
    s_i32_4 = ops::i32_load(vm, 0, l77, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 17usize, l78, l3, l4, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
    'blk_8: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            l83 = l69;
            l84 = l79;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l80)?;
            ops::i32_store(vm, 0, l85, 4u32, l82)?;
            ops::i32_store(vm, 0, l85, 8u32, l83)?;
            ops::i32_store(vm, 0, l85, 12u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l86);
        } else {
        }
    }
    l87 = 1i32;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l77, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l48, s_i32_1, host)?;
    l88 = s_i32_0;
    l89 = l69;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
    l91 = l90;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store8(vm, 0, l92, 0u32, l87)?;
    ops::i32_store(vm, 0, l92, 4u32, l88)?;
    ops::i32_store(vm, 0, l92, 8u32, l89)?;
    ops::i32_store(vm, 0, l92, 12u32, l91)?;
    l93 = l92;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l93);
    }

    #[inline(never)]
    pub fn f_ff8691d7645b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l8 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l9, 20u32, 114i32)?;
    ops::i32_store8(vm, 0, l9, 21u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, l8, l2, l4, host)?;
            l10 = s_i32_0;
            'blk_2: {
                if l6 != 0 {
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l4, host)?;
                    s_i64_3 = ops::i64_load(vm, 0, l10, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i32_1, l4, s_i64_3, 1i32, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l8, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    'blk_3: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l13 = 1i32;
                            l14 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_0;
                            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                            l16 = l15;
                            l17 = l12;
                            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store8(vm, 0, l19, 0u32, l13)?;
                            ops::i32_store8(vm, 0, l19, 1u32, l14)?;
                            ops::i32_store(vm, 0, l19, 4u32, l16)?;
                            ops::i32_store(vm, 0, l19, 8u32, l17)?;
                            ops::i32_store(vm, 0, l19, 12u32, l18)?;
                            l20 = l19;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l20);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 7309948165252804438i64)?;
                    ops::i32_store8(vm, 0, l21, 24u32, 116i32)?;
                    ops::i32_store8(vm, 0, l21, 25u32, 117i32)?;
                    ops::i32_store8(vm, 0, l21, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l21, 27u32, 110i32)?;
                    ops::i32_store8(vm, 0, l21, 28u32, 39i32)?;
                    s_i32_4 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_4 = ops::i32_load(vm, 0, s_i32_4, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 7usize, l21, l4, l5, 0i64, ops::i64_extend_i32_u(s_i32_4), host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    'blk_4: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l23 = 1i32;
                            l24 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                            l26 = l25;
                            l27 = l12;
                            l28 = l22;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store8(vm, 0, l29, 0u32, l23)?;
                            ops::i32_store8(vm, 0, l29, 1u32, l24)?;
                            ops::i32_store(vm, 0, l29, 4u32, l26)?;
                            ops::i32_store(vm, 0, l29, 8u32, l27)?;
                            ops::i32_store(vm, 0, l29, 12u32, l28)?;
                            l30 = l29;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l30);
                        } else {
                        }
                    }
                    l31 = 1i32;
                    l32 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l33 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l35, 16u32, l33)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l35, 20u32, l34)?;
                    l36 = l35;
                    l37 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l40, 1u32, l32)?;
                    ops::i32_store(vm, 0, l40, 4u32, l36)?;
                    ops::i32_store(vm, 0, l40, 8u32, l37)?;
                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                    l41 = l40;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l41);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 4i64, host)?;
            l42 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
            'blk_5: {
                if ops::i64_eq(s_i64_0, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, l4, l42, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_2 = ops::i64_load(vm, 0, l10, 0u32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l43 = s_i32_4;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l43, 16u32, 2841334263706907175i64)?;
                    ops::i32_store8(vm, 0, l43, 24u32, 32i32)?;
                    ops::i32_store8(vm, 0, l43, 25u32, 98i32)?;
                    ops::i32_store8(vm, 0, l43, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l43, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l43, 28u32, 99i32)?;
                    ops::i32_store8(vm, 0, l43, 29u32, 107i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l0, l1, s_i64_2, l42, l43, l4, l5, 0i32, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l45 = 1i32;
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            l48 = l47;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
                            l50 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l51, 1u32, l46)?;
                            ops::i32_store(vm, 0, l51, 4u32, l48)?;
                            ops::i32_store(vm, 0, l51, 8u32, l49)?;
                            ops::i32_store(vm, 0, l51, 12u32, l50)?;
                            l52 = l51;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    l53 = 1i32;
                    l54 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 16u32, l55)?;
                    s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l56, s_i32_1, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l58 = s_i32_0;
                    l59 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l60 = s_i32_0;
                    vm.memory_copy(0, 0, l60, l58, 28i32, host)?;
                    ops::i32_store8(vm, 0, l60, 24u32, l59)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store8(vm, 0, l64, 0u32, l53)?;
                    ops::i32_store8(vm, 0, l64, 1u32, l54)?;
                    ops::i32_store(vm, 0, l64, 4u32, l57)?;
                    ops::i32_store(vm, 0, l64, 8u32, l61)?;
                    ops::i32_store(vm, 0, l64, 12u32, l63)?;
                    l65 = l64;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l65);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l4, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l10, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i32_1, l4, s_i64_3, 0i32, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l8, host)?;
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l68 = 1i32;
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    l72 = l67;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 12u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store8(vm, 0, l74, 0u32, l68)?;
                    ops::i32_store8(vm, 0, l74, 1u32, l69)?;
                    ops::i32_store(vm, 0, l74, 4u32, l71)?;
                    ops::i32_store(vm, 0, l74, 8u32, l72)?;
                    ops::i32_store(vm, 0, l74, 12u32, l73)?;
                    l75 = l74;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l75);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l77, 16u32, 2841334263706907175i64)?;
            s_i32_4 = ops::i32_load(vm, 0, l76, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 7usize, l77, l4, l5, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l78 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
            'blk_9: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l79 = 1i32;
                    l80 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    l82 = l81;
                    l83 = l67;
                    l84 = l78;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l79)?;
                    ops::i32_store8(vm, 0, l85, 1u32, l80)?;
                    ops::i32_store(vm, 0, l85, 4u32, l82)?;
                    ops::i32_store(vm, 0, l85, 8u32, l83)?;
                    ops::i32_store(vm, 0, l85, 12u32, l84)?;
                    l86 = l85;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l86);
                } else {
                }
            }
            l87 = 1i32;
            l88 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l90, 16u32, l89)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l76, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l90, s_i32_1, host)?;
            l91 = s_i32_0;
            l92 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store8(vm, 0, l95, 0u32, l87)?;
            ops::i32_store8(vm, 0, l95, 1u32, l88)?;
            ops::i32_store(vm, 0, l95, 4u32, l91)?;
            ops::i32_store(vm, 0, l95, 8u32, l92)?;
            ops::i32_store(vm, 0, l95, 12u32, l94)?;
            l96 = l95;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l96);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l97 = s_i32_1;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l97, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l97, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l97, 18u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l97, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
            'blk_11: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l99 = 1i32;
                    l100 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    l103 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                    l105 = s_i32_1;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l105, 16u32, 7309940498719142439i64)?;
                    ops::i64_store(vm, 0, l105, 24u32, 2334402177141994851i64)?;
                    ops::i64_store(vm, 0, l105, 32u32, 2338600898398019939i64)?;
                    l106 = l105;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l4, l5, host)?;
                    l107 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 54i32, host)?;
                    l108 = s_i32_1;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l108, 16u32, 8749489599638890784i64)?;
                    ops::i64_store(vm, 0, l108, 24u32, 7234319696884687136i64)?;
                    ops::i64_store(vm, 0, l108, 32u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l108, 40u32, 7956018264456437857i64)?;
                    ops::i32_store8(vm, 0, l108, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l108, 49u32, 32i32)?;
                    ops::i32_store8(vm, 0, l108, 50u32, 98i32)?;
                    ops::i32_store8(vm, 0, l108, 51u32, 111i32)?;
                    ops::i32_store8(vm, 0, l108, 52u32, 100i32)?;
                    ops::i32_store8(vm, 0, l108, 53u32, 121i32)?;
                    l109 = l108;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l110 = s_i32_1;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l110, 16u32, l106)?;
                    ops::i32_store(vm, 0, l110, 20u32, l107)?;
                    ops::i32_store(vm, 0, l110, 24u32, l109)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l104, l110, host)?;
                    l111 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store8(vm, 0, l112, 0u32, l99)?;
                    ops::i32_store8(vm, 0, l112, 1u32, l100)?;
                    ops::i32_store(vm, 0, l112, 4u32, l102)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l112, 8u32, l103)?;
                    ops::i32_store(vm, 0, l112, 12u32, l111)?;
                    l113 = l112;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l113);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l98, 4u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, ops::i64_extend_i32_u(s_i32_1), 1i64, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l98, s_i64_1, host)?;
            l114 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l1, l2, l4, l6, host)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l116 = 1i32;
                    l117 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                    l119 = l118;
                    s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
                    l120 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l115, 12u32)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store8(vm, 0, l122, 0u32, l116)?;
                    ops::i32_store8(vm, 0, l122, 1u32, l117)?;
                    ops::i32_store(vm, 0, l122, 4u32, l119)?;
                    ops::i32_store(vm, 0, l122, 8u32, l120)?;
                    ops::i32_store(vm, 0, l122, 12u32, l121)?;
                    l123 = l122;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l123);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
            l124 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l125, 16u32, 7017487997916770855i64)?;
            ops::i32_store8(vm, 0, l125, 24u32, 108i32)?;
            ops::i32_store8(vm, 0, l125, 25u32, 108i32)?;
            s_i32_4 = ops::i32_load(vm, 0, l124, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 7usize, l125, l4, l5, l114, ops::i64_extend_i32_u(s_i32_4), host)?;
            l126 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
            'blk_13: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l127 = 1i32;
                    l128 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                    l130 = l129;
                    s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
                    l131 = s_i32_0;
                    l132 = l126;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store8(vm, 0, l133, 0u32, l127)?;
                    ops::i32_store8(vm, 0, l133, 1u32, l128)?;
                    ops::i32_store(vm, 0, l133, 4u32, l130)?;
                    ops::i32_store(vm, 0, l133, 8u32, l131)?;
                    ops::i32_store(vm, 0, l133, 12u32, l132)?;
                    l134 = l133;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    vm.deduct_1(host)?;
                    return Ok(l134);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 18usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 3i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, s_i64_0, host)?;
            l135 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l135, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l135, s_i32_1, host)?;
            l136 = l124;
            s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
            l137 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l136, 4u32)?;
            l138 = s_i32_0;
            l139 = 0i32;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l139, l138) != 0 {
                        break 'blk_14;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l137, ops::i32_mul(l139, 4i32)), 0u32)?;
                    l140 = s_i32_0;
                    'blk_16: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l135, l140, host)?;
                    }
                    l139 = ops::i32_add(l139, 1i32);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l135, s_i32_1, host)?;
            l141 = 1i32;
            l142 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l135, host)?;
            l143 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
            l144 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
            l146 = l145;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l147 = s_i32_0;
            ops::i32_store8(vm, 0, l147, 0u32, l141)?;
            ops::i32_store8(vm, 0, l147, 1u32, l142)?;
            ops::i32_store(vm, 0, l147, 4u32, l143)?;
            ops::i32_store(vm, 0, l147, 8u32, l144)?;
            ops::i32_store(vm, 0, l147, 12u32, l146)?;
            l148 = l147;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l148);
        } else {
        }
    }
    l149 = 0i32;
    l150 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l151 = s_i32_0;
    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
    l152 = l151;
    l153 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l154 = s_i32_0;
    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
    ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
    l155 = l154;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l156 = s_i32_0;
    ops::i32_store8(vm, 0, l156, 0u32, l149)?;
    ops::i32_store8(vm, 0, l156, 1u32, l150)?;
    ops::i32_store(vm, 0, l156, 4u32, l152)?;
    ops::i32_store(vm, 0, l156, 8u32, l153)?;
    ops::i32_store(vm, 0, l156, 12u32, l155)?;
    l157 = l156;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l157);
    }

    #[inline(never)]
    pub fn f_91b2e208a76c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l8 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l10 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_2: {
                if ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
                            l11 = s_i32_1;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l11, 16u32, 118i32)?;
                            ops::i32_store8(vm, 0, l11, 17u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l11, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l12 = s_i32_0;
                    l13 = 1i32;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
                    l17 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 55i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 39i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 39i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 8223683306486719822i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 7214878127937582447i64)?;
                    ops::i64_store(vm, 0, l19, 32u32, 7598805615169528677i64)?;
                    ops::i64_store(vm, 0, l19, 40u32, 2334398928754273903i64)?;
                    ops::i32_store8(vm, 0, l19, 48u32, 39i32)?;
                    ops::i32_store8(vm, 0, l19, 49u32, 99i32)?;
                    ops::i32_store8(vm, 0, l19, 50u32, 111i32)?;
                    ops::i32_store8(vm, 0, l19, 51u32, 110i32)?;
                    ops::i32_store8(vm, 0, l19, 52u32, 115i32)?;
                    ops::i32_store8(vm, 0, l19, 53u32, 116i32)?;
                    ops::i32_store8(vm, 0, l19, 54u32, 32i32)?;
                    l20 = l19;
                    l21 = l12;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l22, 16u32, 7935391090216939040i64)?;
                    ops::i64_store(vm, 0, l22, 24u32, 2843008779964937327i64)?;
                    ops::i32_store8(vm, 0, l22, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l22, 33u32, 97i32)?;
                    ops::i32_store8(vm, 0, l22, 34u32, 116i32)?;
                    ops::i32_store8(vm, 0, l22, 35u32, 32i32)?;
                    l23 = l22;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l24 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l25, 16u32, l20)?;
                    ops::i32_store(vm, 0, l25, 20u32, l21)?;
                    ops::i32_store(vm, 0, l25, 24u32, l23)?;
                    ops::i32_store(vm, 0, l25, 28u32, l24)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l18, l25, host)?;
                    vm.deduct_1(host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l13)?;
                    ops::i32_store8(vm, 0, l27, 1u32, l14)?;
                    ops::i32_store(vm, 0, l27, 4u32, l16)?;
                    ops::i32_store(vm, 0, l27, 8u32, l17)?;
                    ops::i32_store(vm, 0, l27, 12u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l28);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l8, l2, l4, host)?;
            l29 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
            l30 = s_i32_2;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7793233355888420449i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l30, 26u32, 39i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, l10, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l32 = 1i32;
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    l36 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l31, 32u32)?;
                    l37 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l38 = s_i32_0;
                    vm.memory_copy(0, 0, l38, l36, 28i32, host)?;
                    ops::i64_store(vm, 0, l38, 0u32, l37)?;
                    l39 = l38;
                    s_i32_0 = ops::i32_load(vm, 0, l31, 40u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l32)?;
                    ops::i32_store8(vm, 0, l41, 1u32, l33)?;
                    ops::i32_store(vm, 0, l41, 4u32, l35)?;
                    ops::i32_store(vm, 0, l41, 8u32, l39)?;
                    ops::i32_store(vm, 0, l41, 12u32, l40)?;
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l42);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l31, 32u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, s_i64_1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l43 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l29, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 4i64, host)?;
            l44 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l46, 16u32, l45)?;
            s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l46, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            l47 = s_i32_0;
            l48 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l31, 32u32)?;
            l49 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l50 = s_i32_0;
            vm.memory_copy(0, 0, l50, l48, 28i32, host)?;
            ops::i64_store(vm, 0, l50, 0u32, l49)?;
            l51 = l50;
            s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
            'blk_6: {
                if ops::i64_eq(s_i64_0, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l31, 32u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 14usize, l0, s_i64_1, l43, l44, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_2 = ops::i64_load(vm, 0, l29, 0u32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
                    l52 = s_i32_4;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7955925570555309095i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 7312272859201107049i64)?;
                    ops::i32_store8(vm, 0, l52, 32u32, 114i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 15usize, l0, l51, s_i64_2, l44, l52, l4, l5, l6, host)?;
                    l53 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l54 = 1i32;
                            l55 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l53, 12u32)?;
                            l59 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store8(vm, 0, l60, 0u32, l54)?;
                            ops::i32_store8(vm, 0, l60, 1u32, l55)?;
                            ops::i32_store(vm, 0, l60, 4u32, l57)?;
                            ops::i32_store(vm, 0, l60, 8u32, l58)?;
                            ops::i32_store(vm, 0, l60, 12u32, l59)?;
                            l61 = l60;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l61);
                        } else {
                        }
                    }
                    l62 = 1i32;
                    l63 = 1i32;
                    s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l47, s_i32_1, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                    l65 = s_i32_0;
                    l66 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l67 = s_i32_0;
                    vm.memory_copy(0, 0, l67, l65, 28i32, host)?;
                    ops::i32_store8(vm, 0, l67, 24u32, l66)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l71, 1u32, l63)?;
                    ops::i32_store(vm, 0, l71, 4u32, l64)?;
                    ops::i32_store(vm, 0, l71, 8u32, l68)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l72);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l51, l4, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l29, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, s_i32_1, l4, s_i64_3, l6, host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l8, host)?;
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l75 = 1i32;
                    l76 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    l79 = l74;
                    s_i32_0 = ops::i32_load(vm, 0, l73, 12u32)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l75)?;
                    ops::i32_store8(vm, 0, l81, 1u32, l76)?;
                    ops::i32_store(vm, 0, l81, 4u32, l78)?;
                    ops::i32_store(vm, 0, l81, 8u32, l79)?;
                    ops::i32_store(vm, 0, l81, 12u32, l80)?;
                    l82 = l81;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l82);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l83 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
            'blk_10: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    l84 = 1i32;
                    l85 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                    l87 = l86;
                    l88 = l74;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l90 = s_i32_1;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l90, 16u32, 8386019334969191463i64)?;
                    ops::i32_store8(vm, 0, l90, 24u32, 32i32)?;
                    l91 = l90;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l92 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                    l93 = s_i32_1;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l93, 16u32, 8319383698989933856i64)?;
                    ops::i64_store(vm, 0, l93, 24u32, 8391173045207982368i64)?;
                    ops::i32_store8(vm, 0, l93, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l93, 33u32, 49i32)?;
                    ops::i32_store8(vm, 0, l93, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l93, 35u32, 105i32)?;
                    ops::i32_store8(vm, 0, l93, 36u32, 110i32)?;
                    ops::i32_store8(vm, 0, l93, 37u32, 105i32)?;
                    ops::i32_store8(vm, 0, l93, 38u32, 116i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                    l94 = s_i32_2;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 18i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l94, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l94, 16u32, 2338042732987834729i64)?;
                    ops::i64_store(vm, 0, l94, 24u32, 7598543875853023333i64)?;
                    ops::i32_store8(vm, 0, l94, 32u32, 111i32)?;
                    ops::i32_store8(vm, 0, l94, 33u32, 110i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l93, l94, host)?;
                    l95 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l96 = s_i32_1;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l96, 16u32, l91)?;
                    ops::i32_store(vm, 0, l96, 20u32, l92)?;
                    ops::i32_store(vm, 0, l96, 24u32, l95)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l89, l96, host)?;
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store8(vm, 0, l98, 0u32, l84)?;
                    ops::i32_store8(vm, 0, l98, 1u32, l85)?;
                    ops::i32_store(vm, 0, l98, 4u32, l87)?;
                    ops::i32_store(vm, 0, l98, 8u32, l88)?;
                    ops::i32_store(vm, 0, l98, 12u32, l97)?;
                    l99 = l98;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l99);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
            'blk_11: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l83, 0i64, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l100 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l101, 16u32, l100)?;
                    s_i32_0 = l101;
                }
            }
            l102 = s_i32_0;
            l103 = 1i32;
            l104 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l47, l102, host)?;
            l105 = s_i32_0;
            l106 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store8(vm, 0, l109, 0u32, l103)?;
            ops::i32_store8(vm, 0, l109, 1u32, l104)?;
            ops::i32_store(vm, 0, l109, 4u32, l105)?;
            ops::i32_store(vm, 0, l109, 8u32, l106)?;
            ops::i32_store(vm, 0, l109, 12u32, l108)?;
            l110 = l109;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l110);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l111 = s_i32_1;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l111, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l111, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l111, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l111, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l111, 20u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l111, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l112 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_13: {
                if ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l112, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l112, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
                            l113 = s_i32_1;
                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                            ops::i32_store(vm, 0, l113, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l113, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l113, 16u32, 118i32)?;
                            ops::i32_store8(vm, 0, l113, 17u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l113, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    vm.deduct_1(host)?;
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l114 = 1i32;
                    l115 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                    l117 = l116;
                    l118 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
                    l120 = s_i32_1;
                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                    ops::i32_store(vm, 0, l120, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l120, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l120, 16u32, 8223683306486719822i64)?;
                    ops::i64_store(vm, 0, l120, 24u32, 7214878127937582447i64)?;
                    ops::i64_store(vm, 0, l120, 32u32, 7598805615169528677i64)?;
                    ops::i64_store(vm, 0, l120, 40u32, 8317708033448767087i64)?;
                    ops::i32_store8(vm, 0, l120, 48u32, 116i32)?;
                    ops::i32_store8(vm, 0, l120, 49u32, 32i32)?;
                    l121 = l120;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l112, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    l122 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
                    l123 = s_i32_1;
                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                    ops::i32_store(vm, 0, l123, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l123, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l123, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l123, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l123, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l123, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l123, 20u32, 32i32)?;
                    l124 = l123;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l125 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                    l126 = s_i32_1;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l126, 16u32, 8749489599638890784i64)?;
                    ops::i64_store(vm, 0, l126, 24u32, 7234319696884687136i64)?;
                    ops::i32_store8(vm, 0, l126, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l126, 33u32, 97i32)?;
                    ops::i32_store8(vm, 0, l126, 34u32, 115i32)?;
                    ops::i32_store8(vm, 0, l126, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l126, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l126, 37u32, 32i32)?;
                    ops::i32_store8(vm, 0, l126, 38u32, 100i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                    l127 = s_i32_2;
                    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                    ops::i32_store(vm, 0, l127, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l127, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l127, 16u32, 8391086214977253993i64)?;
                    ops::i64_store(vm, 0, l127, 24u32, 2338615488418247777i64)?;
                    ops::i32_store8(vm, 0, l127, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l127, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l127, 34u32, 115i32)?;
                    ops::i32_store8(vm, 0, l127, 35u32, 105i32)?;
                    ops::i32_store8(vm, 0, l127, 36u32, 100i32)?;
                    ops::i32_store8(vm, 0, l127, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l127, 38u32, 32i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
                    l128 = s_i32_3;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l128, 16u32, 7954874742192762465i64)?;
                    ops::i64_store(vm, 0, l128, 24u32, 7165064700875793780i64)?;
                    ops::i32_store8(vm, 0, l128, 32u32, 107i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l127, l128, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l126, s_i32_2, host)?;
                    l129 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l130 = s_i32_1;
                    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                    ops::i32_store(vm, 0, l130, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l130, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l130, 16u32, l121)?;
                    ops::i32_store(vm, 0, l130, 20u32, l122)?;
                    ops::i32_store(vm, 0, l130, 24u32, l124)?;
                    ops::i32_store(vm, 0, l130, 28u32, l125)?;
                    ops::i32_store(vm, 0, l130, 32u32, l129)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l119, l130, host)?;
                    l131 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l132 = s_i32_0;
                    ops::i32_store8(vm, 0, l132, 0u32, l114)?;
                    ops::i32_store8(vm, 0, l132, 1u32, l115)?;
                    ops::i32_store(vm, 0, l132, 4u32, l117)?;
                    ops::i32_store(vm, 0, l132, 8u32, l118)?;
                    ops::i32_store(vm, 0, l132, 12u32, l131)?;
                    l133 = l132;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l133);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l8, l2, l4, host)?;
            l134 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l135 = s_i32_2;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l135, 16u32, 7144715009547069025i64)?;
            ops::i32_store8(vm, 0, l135, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l135, 25u32, 110i32)?;
            ops::i32_store8(vm, 0, l135, 26u32, 115i32)?;
            ops::i32_store8(vm, 0, l135, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l135, 28u32, 39i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, l112, l135, host)?;
            l136 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l136, 0u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l137 = 1i32;
                    l138 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l139 = s_i32_0;
                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                    l140 = l139;
                    l141 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l136, 32u32)?;
                    l142 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l143 = s_i32_0;
                    vm.memory_copy(0, 0, l143, l141, 28i32, host)?;
                    ops::i64_store(vm, 0, l143, 0u32, l142)?;
                    l144 = l143;
                    s_i32_0 = ops::i32_load(vm, 0, l136, 40u32)?;
                    l145 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store8(vm, 0, l146, 0u32, l137)?;
                    ops::i32_store8(vm, 0, l146, 1u32, l138)?;
                    ops::i32_store(vm, 0, l146, 4u32, l140)?;
                    ops::i32_store(vm, 0, l146, 8u32, l144)?;
                    ops::i32_store(vm, 0, l146, 12u32, l145)?;
                    l147 = l146;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l147);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l136, 32u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, s_i64_1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l148 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l134, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 4i64, host)?;
            l149 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l150 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l151 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l152 = s_i32_0;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l152, 16u32, l150)?;
            ops::i32_store(vm, 0, l152, 20u32, l151)?;
            s_i32_1 = ops::i32_load(vm, 0, l136, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l152, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l136, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            l153 = s_i32_0;
            l154 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l136, 32u32)?;
            l155 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l156 = s_i32_0;
            vm.memory_copy(0, 0, l156, l154, 28i32, host)?;
            ops::i64_store(vm, 0, l156, 0u32, l155)?;
            l157 = l156;
            s_i64_0 = ops::i64_load(vm, 0, l134, 8u32)?;
            'blk_17: {
                if ops::i64_eq(s_i64_0, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l136, 32u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 14usize, l0, s_i64_1, l148, l149, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i64_2 = ops::i64_load(vm, 0, l134, 0u32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
                    l158 = s_i32_4;
                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                    ops::i32_store(vm, 0, l158, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l158, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l158, 16u32, 2316948572428264231i64)?;
                    ops::i64_store(vm, 0, l158, 24u32, 7596553777019711081i64)?;
                    ops::i32_store8(vm, 0, l158, 32u32, 122i32)?;
                    ops::i32_store8(vm, 0, l158, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l158, 34u32, 114i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 15usize, l0, l157, s_i64_2, l149, l158, l4, l5, l6, host)?;
                    l159 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l159, 0u32)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l160 = 1i32;
                            l161 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l162 = s_i32_0;
                            ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                            ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                            l163 = l162;
                            s_i32_0 = ops::i32_load(vm, 0, l159, 8u32)?;
                            l164 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l159, 12u32)?;
                            l165 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l166 = s_i32_0;
                            ops::i32_store8(vm, 0, l166, 0u32, l160)?;
                            ops::i32_store8(vm, 0, l166, 1u32, l161)?;
                            ops::i32_store(vm, 0, l166, 4u32, l163)?;
                            ops::i32_store(vm, 0, l166, 8u32, l164)?;
                            ops::i32_store(vm, 0, l166, 12u32, l165)?;
                            l167 = l166;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l167);
                        } else {
                        }
                    }
                    l168 = 1i32;
                    l169 = 1i32;
                    s_i32_1 = ops::i32_load(vm, 0, l159, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l153, s_i32_1, host)?;
                    l170 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l159, 8u32)?;
                    l171 = s_i32_0;
                    l172 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l173 = s_i32_0;
                    vm.memory_copy(0, 0, l173, l171, 28i32, host)?;
                    ops::i32_store8(vm, 0, l173, 24u32, l172)?;
                    l174 = l173;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l175 = s_i32_0;
                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                    l176 = l175;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l177 = s_i32_0;
                    ops::i32_store8(vm, 0, l177, 0u32, l168)?;
                    ops::i32_store8(vm, 0, l177, 1u32, l169)?;
                    ops::i32_store(vm, 0, l177, 4u32, l170)?;
                    ops::i32_store(vm, 0, l177, 8u32, l174)?;
                    ops::i32_store(vm, 0, l177, 12u32, l176)?;
                    l178 = l177;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l178);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l157, l4, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l134, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, s_i32_1, l4, s_i64_3, l6, host)?;
            l179 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l8, host)?;
            l180 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l181 = 1i32;
                    l182 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l183 = s_i32_0;
                    ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
                    ops::i32_store(vm, 0, l183, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l183, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
                    l184 = l183;
                    l185 = l180;
                    s_i32_0 = ops::i32_load(vm, 0, l179, 12u32)?;
                    l186 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store8(vm, 0, l187, 0u32, l181)?;
                    ops::i32_store8(vm, 0, l187, 1u32, l182)?;
                    ops::i32_store(vm, 0, l187, 4u32, l184)?;
                    ops::i32_store(vm, 0, l187, 8u32, l185)?;
                    ops::i32_store(vm, 0, l187, 12u32, l186)?;
                    l188 = l187;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l188);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l179, 4u32)?;
            l189 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l190 = s_i32_0;
            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
            ops::i32_store(vm, 0, l190, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l190, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l190, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l190, 17u32, 99i32)?;
            ops::i32_store8(vm, 0, l190, 18u32, 111i32)?;
            ops::i32_store8(vm, 0, l190, 19u32, 110i32)?;
            ops::i32_store8(vm, 0, l190, 20u32, 115i32)?;
            ops::i32_store8(vm, 0, l190, 21u32, 116i32)?;
            ops::i32_store8(vm, 0, l190, 22u32, 39i32)?;
            s_i32_4 = ops::i32_load(vm, 0, l189, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 20usize, l190, l4, l5, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l191 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l191, 4u32)?;
            'blk_21: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l192 = 1i32;
                    l193 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l194 = s_i32_0;
                    ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                    ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                    l195 = l194;
                    l196 = l180;
                    l197 = l191;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l198 = s_i32_0;
                    ops::i32_store8(vm, 0, l198, 0u32, l192)?;
                    ops::i32_store8(vm, 0, l198, 1u32, l193)?;
                    ops::i32_store(vm, 0, l198, 4u32, l195)?;
                    ops::i32_store(vm, 0, l198, 8u32, l196)?;
                    ops::i32_store(vm, 0, l198, 12u32, l197)?;
                    l199 = l198;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l199);
                } else {
                }
            }
            l200 = 1i32;
            l201 = 1i32;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l189, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l153, s_i32_1, host)?;
            l202 = s_i32_0;
            l203 = l180;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l204 = s_i32_0;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l205 = l204;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l206 = s_i32_0;
            ops::i32_store8(vm, 0, l206, 0u32, l200)?;
            ops::i32_store8(vm, 0, l206, 1u32, l201)?;
            ops::i32_store(vm, 0, l206, 4u32, l202)?;
            ops::i32_store(vm, 0, l206, 8u32, l203)?;
            ops::i32_store(vm, 0, l206, 12u32, l205)?;
            l207 = l206;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l207);
        } else {
        }
    }
    l208 = 0i32;
    l209 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l210 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
    ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
    l211 = l210;
    l212 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l213 = s_i32_0;
    ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
    ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
    l214 = l213;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l215 = s_i32_0;
    ops::i32_store8(vm, 0, l215, 0u32, l208)?;
    ops::i32_store8(vm, 0, l215, 1u32, l209)?;
    ops::i32_store(vm, 0, l215, 4u32, l211)?;
    ops::i32_store(vm, 0, l215, 8u32, l212)?;
    ops::i32_store(vm, 0, l215, 12u32, l214)?;
    l216 = l215;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l216);
    }

    #[inline(never)]
    pub fn f_accb4d9299a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l8 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l10 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_2: {
                if ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
                            l11 = s_i32_1;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l11, 16u32, 118i32)?;
                            ops::i32_store8(vm, 0, l11, 17u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l11, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    l16 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l18 = s_i32_1;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l18, 16u32, 2334393381065944914i64)?;
                    ops::i32_store8(vm, 0, l18, 24u32, 39i32)?;
                    l19 = l18;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    l20 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
                    l21 = s_i32_1;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 8390046051173867559i64)?;
                    ops::i64_store(vm, 0, l21, 24u32, 7022366830532846112i64)?;
                    ops::i64_store(vm, 0, l21, 32u32, 7526756837608416628i64)?;
                    ops::i64_store(vm, 0, l21, 40u32, 6998637201805485856i64)?;
                    ops::i32_store8(vm, 0, l21, 48u32, 116i32)?;
                    ops::i32_store8(vm, 0, l21, 49u32, 32i32)?;
                    l22 = l21;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l23 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l24 = s_i32_1;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l24, 16u32, l19)?;
                    ops::i32_store(vm, 0, l24, 20u32, l20)?;
                    ops::i32_store(vm, 0, l24, 24u32, l22)?;
                    ops::i32_store(vm, 0, l24, 28u32, l23)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l24, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l12)?;
                    ops::i32_store8(vm, 0, l26, 1u32, l13)?;
                    ops::i32_store(vm, 0, l26, 4u32, l15)?;
                    ops::i32_store(vm, 0, l26, 8u32, l16)?;
                    ops::i32_store(vm, 0, l26, 12u32, l25)?;
                    l27 = l26;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l27);
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l8, l2, l4, host)?;
            l28 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 8297636514153916001i64)?;
            ops::i32_store8(vm, 0, l29, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l29, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 26u32, 39i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, l10, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = 1i32;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    l35 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l30, 16u32)?;
                    l36 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l37 = s_i32_0;
                    vm.memory_copy(0, 0, l37, l35, 28i32, host)?;
                    ops::i64_store(vm, 0, l37, 0u32, l36)?;
                    l38 = l37;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 24u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l40, 1u32, l32)?;
                    ops::i32_store(vm, 0, l40, 4u32, l34)?;
                    ops::i32_store(vm, 0, l40, 8u32, l38)?;
                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                    l41 = l40;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l41);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l30, 16u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, s_i64_1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l42 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l28, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 4i64, host)?;
            l43 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l45, 16u32, l44)?;
            s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l45, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l30, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            l46 = s_i32_0;
            l47 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l30, 16u32)?;
            l48 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l49 = s_i32_0;
            vm.memory_copy(0, 0, l49, l47, 28i32, host)?;
            ops::i64_store(vm, 0, l49, 0u32, l48)?;
            l50 = l49;
            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
            'blk_6: {
                if ops::i64_eq(s_i64_0, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l30, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_ret_i32(vm, c_map, 14usize, l0, s_i64_1, l42, l43, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_2 = ops::i64_load(vm, 0, l28, 0u32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
                    l51 = s_i32_4;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 7022836022759486247i64)?;
                    ops::i32_store8(vm, 0, l51, 24u32, 108i32)?;
                    ops::i32_store8(vm, 0, l51, 25u32, 117i32)?;
                    ops::i32_store8(vm, 0, l51, 26u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 15usize, l0, l50, s_i64_2, l43, l51, l4, l5, l6, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l53 = 1i32;
                            l54 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                            l56 = l55;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                            l57 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 12u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store8(vm, 0, l59, 0u32, l53)?;
                            ops::i32_store8(vm, 0, l59, 1u32, l54)?;
                            ops::i32_store(vm, 0, l59, 4u32, l56)?;
                            ops::i32_store(vm, 0, l59, 8u32, l57)?;
                            ops::i32_store(vm, 0, l59, 12u32, l58)?;
                            l60 = l59;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l60);
                        } else {
                        }
                    }
                    l61 = 1i32;
                    l62 = 1i32;
                    s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l46, s_i32_1, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                    l64 = s_i32_0;
                    l65 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l66 = s_i32_0;
                    vm.memory_copy(0, 0, l66, l64, 28i32, host)?;
                    ops::i32_store8(vm, 0, l66, 24u32, l65)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l61)?;
                    ops::i32_store8(vm, 0, l70, 1u32, l62)?;
                    ops::i32_store(vm, 0, l70, 4u32, l63)?;
                    ops::i32_store(vm, 0, l70, 8u32, l67)?;
                    ops::i32_store(vm, 0, l70, 12u32, l69)?;
                    l71 = l70;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l71);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l50, l4, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l28, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, s_i32_1, l4, s_i64_3, l6, host)?;
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l8, host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l74 = 1i32;
                    l75 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    l78 = l73;
                    s_i32_0 = ops::i32_load(vm, 0, l72, 12u32)?;
                    l79 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store8(vm, 0, l80, 0u32, l74)?;
                    ops::i32_store8(vm, 0, l80, 1u32, l75)?;
                    ops::i32_store(vm, 0, l80, 4u32, l77)?;
                    ops::i32_store(vm, 0, l80, 8u32, l78)?;
                    ops::i32_store(vm, 0, l80, 12u32, l79)?;
                    l81 = l80;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l81);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
            l82 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l83, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l83, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l83, 18u32, 101i32)?;
            ops::i32_store8(vm, 0, l83, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l83, 20u32, 39i32)?;
            s_i32_4 = ops::i32_load(vm, 0, l82, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 19usize, l83, l4, l5, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
            'blk_10: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l85 = 1i32;
                    l86 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    l88 = l87;
                    l89 = l73;
                    l90 = l84;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l85)?;
                    ops::i32_store8(vm, 0, l91, 1u32, l86)?;
                    ops::i32_store(vm, 0, l91, 4u32, l88)?;
                    ops::i32_store(vm, 0, l91, 8u32, l89)?;
                    ops::i32_store(vm, 0, l91, 12u32, l90)?;
                    l92 = l91;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l92);
                } else {
                }
            }
            l93 = 1i32;
            l94 = 1i32;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l82, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l46, s_i32_1, host)?;
            l95 = s_i32_0;
            l96 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l99 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l99, 0u32, l93)?;
            ops::i32_store8(vm, 0, l99, 1u32, l94)?;
            ops::i32_store(vm, 0, l99, 4u32, l95)?;
            ops::i32_store(vm, 0, l99, 8u32, l96)?;
            ops::i32_store(vm, 0, l99, 12u32, l98)?;
            l100 = l99;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l100);
        } else {
        }
    }
    l101 = 0i32;
    l102 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l103 = s_i32_0;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    l104 = l103;
    l105 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l106 = s_i32_0;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    l107 = l106;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l108 = s_i32_0;
    ops::i32_store8(vm, 0, l108, 0u32, l101)?;
    ops::i32_store8(vm, 0, l108, 1u32, l102)?;
    ops::i32_store(vm, 0, l108, 4u32, l104)?;
    ops::i32_store(vm, 0, l108, 8u32, l105)?;
    ops::i32_store(vm, 0, l108, 12u32, l107)?;
    l109 = l108;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l109);
    }

    #[inline(never)]
    pub fn f_19389ccd2c29_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, l3, l4, l5, l6, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    l12 = l0;
    l13 = l1;
    l14 = l2;
    l15 = l3;
    l16 = l4;
    l17 = l5;
    l18 = l6;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    let __t0 = l12;
    let __t1 = l13;
    let __t2 = l14;
    let __t3 = l15;
    let __t4 = l16;
    let __t5 = l17;
    let __t6 = l18;
    return dispatch.tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_19389ccd2c29(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_19389ccd2c29_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_346958ab120b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut l32: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l8, l2, l4, host)?;
    l9 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
    l10 = s_i64_0;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l4, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l11 = s_i32_6;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l11, 16u32, 7309464380153821556i64)?;
    ops::i32_store8(vm, 0, l11, 24u32, 114i32)?;
    ops::i32_store8(vm, 0, l11, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l11, 26u32, 110i32)?;
    ops::i32_store8(vm, 0, l11, 27u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, l4, l5, l10, l3, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l13)?;
            ops::i32_store(vm, 0, l18, 4u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l19);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 0u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
    l21 = s_i32_3;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 18i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 18i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l21, 16u32, 7309464380153821556i64)?;
    ops::i64_store(vm, 0, l21, 24u32, 8245921732048609650i64)?;
    ops::i32_store8(vm, 0, l21, 32u32, 32i32)?;
    ops::i32_store8(vm, 0, l21, 33u32, 39i32)?;
    l22 = l21;
    l23 = l3;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l24 = s_i32_3;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l24, 16u32, 39i32)?;
    l25 = l24;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l26 = s_i32_3;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l26, 16u32, l22)?;
    ops::i32_store(vm, 0, l26, 20u32, l23)?;
    ops::i32_store(vm, 0, l26, 24u32, l25)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l26, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, s_i32_2, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l31 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
            l32 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l33 = s_i32_0;
            vm.memory_copy(0, 0, l33, l31, 28i32, host)?;
            ops::i64_store(vm, 0, l33, 0u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l33, l8, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 16u32)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l28)?;
            ops::i32_store(vm, 0, l36, 4u32, l30)?;
            ops::i32_store(vm, 0, l36, 8u32, l34)?;
            ops::i32_store(vm, 0, l36, 12u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
    l38 = s_i32_1;
    s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
    l39 = s_i64_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l40 = s_i32_1;
    vm.memory_copy(0, 0, l40, l38, 28i32, host)?;
    ops::i64_store(vm, 0, l40, 0u32, l39)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
    l41 = s_i32_6;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 18i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 18i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l41, 16u32, 7598543875853023333i64)?;
    ops::i64_store(vm, 0, l41, 24u32, 7021786302599163503i64)?;
    ops::i32_store8(vm, 0, l41, 32u32, 110i32)?;
    ops::i32_store8(vm, 0, l41, 33u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, l40, l4, l5, l10, l3, l41, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l43)?;
            ops::i32_store(vm, 0, l48, 4u32, l45)?;
            ops::i32_store(vm, 0, l48, 8u32, l46)?;
            ops::i32_store(vm, 0, l48, 12u32, l47)?;
            l49 = l48;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l49);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, s_i32_1, l6, host)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l51 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l51)?;
            ops::i32_store(vm, 0, l56, 4u32, l53)?;
            ops::i32_store(vm, 0, l56, 8u32, l54)?;
            ops::i32_store(vm, 0, l56, 12u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l50, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 9usize, l0, s_i32_1, l4, l5, l10, l3, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l60 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            l63 = l59;
            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l60)?;
            ops::i32_store(vm, 0, l65, 4u32, l62)?;
            ops::i32_store(vm, 0, l65, 8u32, l63)?;
            ops::i32_store(vm, 0, l65, 12u32, l64)?;
            l66 = l65;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l66);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
    l67 = s_i32_1;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l67, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l67, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l67, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l67, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l67, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l67, 21u32, 119i32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, l67, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l68 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l69 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l70, 16u32, l69)?;
            s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
            l71 = s_i32_0;
            l72 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l68)?;
            ops::i32_store(vm, 0, l75, 4u32, l71)?;
            ops::i32_store(vm, 0, l75, 8u32, l72)?;
            ops::i32_store(vm, 0, l75, 12u32, l74)?;
            l76 = l75;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l76);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l77 = s_i32_1;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l77, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l77, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l77, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l77, 19u32, 118i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, l77, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
        }
    }
    l78 = s_i32_0;
    l79 = 1i32;
    l80 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l81, 16u32, l80)?;
    s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l81, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
    l82 = s_i32_0;
    l83 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
    l85 = l84;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store8(vm, 0, l86, 0u32, l79)?;
    ops::i32_store(vm, 0, l86, 4u32, l82)?;
    ops::i32_store(vm, 0, l86, 8u32, l83)?;
    ops::i32_store(vm, 0, l86, 12u32, l85)?;
    l87 = l86;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l87);
    }

    #[inline(never)]
    pub fn f_d0b966819e37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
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
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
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
    let mut l116: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l7, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l7, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l7, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l7, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l7, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l7, 21u32, 119i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 5652146674083066469i64)?;
            ops::i32_store8(vm, 0, l13, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l13, 41u32, 119i32)?;
            ops::i32_store8(vm, 0, l13, 42u32, 39i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l14 = s_i32_2;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 2334399978102269984i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 4212947363996988455i64)?;
            ops::i64_store(vm, 0, l14, 32u32, 2965476456813964832i64)?;
            ops::i32_store8(vm, 0, l14, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l14, 41u32, 97i32)?;
            ops::i32_store8(vm, 0, l14, 42u32, 116i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l15 = s_i32_3;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l15, 16u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, l15, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, s_i32_2, host)?;
            l16 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
            l17 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 16u32, l16)?;
            ops::i32_store(vm, 0, l18, 20u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l8)?;
            ops::i32_store(vm, 0, l20, 4u32, l10)?;
            ops::i32_store(vm, 0, l20, 8u32, l11)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l22 = s_i32_1;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l22, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l22, 17u32, 117i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l22, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l22, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l22, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l22, 21u32, 119i32)?;
    ops::i32_store8(vm, 0, l22, 22u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l22, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 59i32, host)?;
            l24 = s_i32_3;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 43i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 43i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 8603368908075050784i64)?;
            ops::i64_store(vm, 0, l24, 32u32, 8391171955404842810i64)?;
            ops::i64_store(vm, 0, l24, 40u32, 8295756336636065138i64)?;
            ops::i64_store(vm, 0, l24, 48u32, 2334956331019166068i64)?;
            ops::i32_store8(vm, 0, l24, 56u32, 97i32)?;
            ops::i32_store8(vm, 0, l24, 57u32, 116i32)?;
            ops::i32_store8(vm, 0, l24, 58u32, 32i32)?;
            l25 = l24;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
            l26 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l27 = s_i32_3;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l25)?;
            ops::i32_store(vm, 0, l27, 20u32, l26)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l27, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, s_i32_2, l5, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                    ops::i32_store(vm, 0, l34, 4u32, l31)?;
                    ops::i32_store(vm, 0, l34, 8u32, l32)?;
                    ops::i32_store(vm, 0, l34, 12u32, l33)?;
                    l35 = l34;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l35);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            l37 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l37, 4i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 6i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
            l38 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l38, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, l37, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l38, s_i32_1, host)?;
            l39 = 0i64;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l39, l37)) != 0 {
                        break 'blk_4;
                    }
                    'blk_6: {
                        if ops::i64_gt_u(l39, 0i64) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l38, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l36, l39, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l38, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l39, 1i64, host)?;
                    l39 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l38, s_i32_1, host)?;
            l40 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l38, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l40)?;
            ops::i32_store(vm, 0, l45, 4u32, l41)?;
            ops::i32_store(vm, 0, l45, 8u32, l42)?;
            ops::i32_store(vm, 0, l45, 12u32, l44)?;
            l46 = l45;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l46);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l47 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            l51 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l53, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l53, 24u32, 7166760226505107232i64)?;
            ops::i32_store8(vm, 0, l53, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l53, 33u32, 62i32)?;
            ops::i32_store8(vm, 0, l53, 34u32, 58i32)?;
            ops::i32_store8(vm, 0, l53, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l53, 36u32, 32i32)?;
            ops::i32_store8(vm, 0, l53, 37u32, 97i32)?;
            ops::i32_store8(vm, 0, l53, 38u32, 102i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l54 = s_i32_2;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l54, 16u32, 8247343429507507572i64)?;
            ops::i64_store(vm, 0, l54, 24u32, 2316951810297062261i64)?;
            ops::i32_store8(vm, 0, l54, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l54, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l54, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l53, l54, host)?;
            l55 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
            l56 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l57 = s_i32_1;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l57, 16u32, l55)?;
            ops::i32_store(vm, 0, l57, 20u32, l56)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l52, l57, host)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l48)?;
            ops::i32_store(vm, 0, l59, 4u32, l50)?;
            ops::i32_store(vm, 0, l59, 8u32, l51)?;
            ops::i32_store(vm, 0, l59, 12u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l47, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l62 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            l64 = l63;
            l65 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l67 = s_i32_1;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l67, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l67, 24u32, 7166760226505107232i64)?;
            ops::i32_store8(vm, 0, l67, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l67, 33u32, 62i32)?;
            ops::i32_store8(vm, 0, l67, 34u32, 58i32)?;
            ops::i32_store8(vm, 0, l67, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l67, 36u32, 32i32)?;
            ops::i32_store8(vm, 0, l67, 37u32, 97i32)?;
            ops::i32_store8(vm, 0, l67, 38u32, 102i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l68 = s_i32_2;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l68, 16u32, 8247343429507507572i64)?;
            ops::i64_store(vm, 0, l68, 24u32, 2316951810297062261i64)?;
            ops::i32_store8(vm, 0, l68, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l68, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l68, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l67, l68, host)?;
            l69 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l61, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l61, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l70 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l71 = s_i32_1;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l71, 16u32, l69)?;
            ops::i32_store(vm, 0, l71, 20u32, l70)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l71, host)?;
            l72 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l62)?;
            ops::i32_store(vm, 0, l73, 4u32, l64)?;
            ops::i32_store(vm, 0, l73, 8u32, l65)?;
            ops::i32_store(vm, 0, l73, 12u32, l72)?;
            l74 = l73;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l74);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    l75 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l76 = s_i32_1;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l76, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l75, l76, host)?;
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l78 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            l80 = l79;
            l81 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 7236832840002447136i64)?;
            ops::i32_store8(vm, 0, l83, 32u32, 105i32)?;
            ops::i32_store8(vm, 0, l83, 33u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 34u32, 103i32)?;
            ops::i32_store8(vm, 0, l83, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l83, 36u32, 115i32)?;
            ops::i32_store8(vm, 0, l83, 37u32, 116i32)?;
            ops::i32_store8(vm, 0, l83, 38u32, 114i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l84 = s_i32_2;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 7308604895910978421i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 8247343429507246368i64)?;
            ops::i32_store8(vm, 0, l84, 32u32, 117i32)?;
            ops::i32_store8(vm, 0, l84, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l84, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l84, 35u32, 78i32)?;
            ops::i32_store8(vm, 0, l84, 36u32, 101i32)?;
            ops::i32_store8(vm, 0, l84, 37u32, 119i32)?;
            ops::i32_store8(vm, 0, l84, 38u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l83, l84, host)?;
            l85 = s_i32_1;
            l86 = l75;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l87 = s_i32_1;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l87, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l87, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l87, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l87, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l87, 20u32, 32i32)?;
            l88 = l87;
            s_i64_1 = ops::i64_load(vm, 0, l61, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l61, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l89 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l90 = s_i32_1;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l90, 16u32, l85)?;
            ops::i32_store(vm, 0, l90, 20u32, l86)?;
            ops::i32_store(vm, 0, l90, 24u32, l88)?;
            ops::i32_store(vm, 0, l90, 28u32, l89)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l82, l90, host)?;
            l91 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store8(vm, 0, l92, 0u32, l78)?;
            ops::i32_store(vm, 0, l92, 4u32, l80)?;
            ops::i32_store(vm, 0, l92, 8u32, l81)?;
            ops::i32_store(vm, 0, l92, 12u32, l91)?;
            l93 = l92;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l93);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
    l94 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l95 = s_i32_1;
    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
    ops::i32_store(vm, 0, l95, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l95, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l95, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l95, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l95, 18u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l94, l95, host)?;
    l96 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    l97 = l98;
    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l100 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    l103 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                    l104 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store8(vm, 0, l105, 0u32, l100)?;
                    ops::i32_store(vm, 0, l105, 4u32, l102)?;
                    ops::i32_store(vm, 0, l105, 8u32, l103)?;
                    ops::i32_store(vm, 0, l105, 12u32, l104)?;
                    l106 = l105;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l106);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_0, host)?;
            l97 = s_i32_0;
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l61, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l61, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l107 = s_i32_3;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l107, 16u32, 7299900016535172211i64)?;
            ops::i64_store(vm, 0, l107, 24u32, 8387223622006349943i64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 20usize, l94, s_i64_1, s_i64_2, l107, host)?;
            l108 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
            'blk_12: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l109 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    l112 = l1;
                    l113 = l108;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store8(vm, 0, l114, 0u32, l109)?;
                    ops::i32_store(vm, 0, l114, 4u32, l111)?;
                    ops::i32_store(vm, 0, l114, 8u32, l112)?;
                    ops::i32_store(vm, 0, l114, 12u32, l113)?;
                    l115 = l114;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l115);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l94, host)?;
            l97 = s_i32_0;
        }
    }
    l116 = l1;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l47, 1i64, host)?;
    l117 = s_i64_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l118 = s_i32_1;
    vm.memory_copy(0, 0, l118, l116, 28i32, host)?;
    ops::i64_store(vm, 0, l118, 0u32, l117)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l119 = s_i32_2;
    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l120 = s_i32_3;
    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
    ops::i32_store(vm, 0, l120, 4u32, 20i32)?;
    ops::i32_store(vm, 0, l120, 8u32, 20i32)?;
    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l120, 16u32, 7234315298837589589i64)?;
    ops::i64_store(vm, 0, l120, 24u32, 8386676065534420768i64)?;
    ops::i32_store8(vm, 0, l120, 32u32, 78i32)?;
    ops::i32_store8(vm, 0, l120, 33u32, 101i32)?;
    ops::i32_store8(vm, 0, l120, 34u32, 119i32)?;
    ops::i32_store8(vm, 0, l120, 35u32, 32i32)?;
    l121 = l120;
    l122 = l75;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
    l123 = s_i32_3;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 26i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 26i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l123, 16u32, 8247343735774584871i64)?;
    ops::i64_store(vm, 0, l123, 24u32, 8391086206589625205i64)?;
    ops::i64_store(vm, 0, l123, 32u32, 6998707544847053409i64)?;
    ops::i32_store8(vm, 0, l123, 40u32, 116i32)?;
    ops::i32_store8(vm, 0, l123, 41u32, 32i32)?;
    l124 = l123;
    s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
    l125 = s_i32_3;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l126 = s_i32_3;
    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
    ops::i32_store(vm, 0, l126, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l126, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l126, 16u32, l121)?;
    ops::i32_store(vm, 0, l126, 20u32, l122)?;
    ops::i32_store(vm, 0, l126, 24u32, l124)?;
    ops::i32_store(vm, 0, l126, 28u32, l125)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l119, l126, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l118, s_i32_2, l5, host)?;
    l127 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l127, 0u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l128 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            l130 = l129;
            s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
            l131 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l127, 12u32)?;
            l132 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store8(vm, 0, l133, 0u32, l128)?;
            ops::i32_store(vm, 0, l133, 4u32, l130)?;
            ops::i32_store(vm, 0, l133, 8u32, l131)?;
            ops::i32_store(vm, 0, l133, 12u32, l132)?;
            l134 = l133;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l134);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
    l135 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
    'blk_14: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l136 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l137 = s_i32_0;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            l138 = l137;
            s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
            l139 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
            l141 = s_i32_1;
            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
            ops::i32_store(vm, 0, l141, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l141, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l141, 16u32, 5653252788339372839i64)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l141, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l141, 25u32, 119i32)?;
            ops::i32_store8(vm, 0, l141, 26u32, 32i32)?;
            l142 = l141;
            l143 = l75;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l144 = s_i32_1;
            ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
            ops::i32_store(vm, 0, l144, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l144, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l144, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l144, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l144, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l144, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l144, 20u32, 32i32)?;
            l145 = l144;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
            l146 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l147 = s_i32_1;
            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
            ops::i32_store(vm, 0, l147, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l147, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l147, 16u32, 8463143809284664608i64)?;
            ops::i64_store(vm, 0, l147, 24u32, 2338600898616127600i64)?;
            ops::i32_store8(vm, 0, l147, 32u32, 108i32)?;
            ops::i32_store8(vm, 0, l147, 33u32, 101i32)?;
            ops::i32_store8(vm, 0, l147, 34u32, 97i32)?;
            ops::i32_store8(vm, 0, l147, 35u32, 115i32)?;
            ops::i32_store8(vm, 0, l147, 36u32, 116i32)?;
            ops::i32_store8(vm, 0, l147, 37u32, 32i32)?;
            ops::i32_store8(vm, 0, l147, 38u32, 111i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l148 = s_i32_2;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l148, 16u32, 8388362703413994862i64)?;
            ops::i64_store(vm, 0, l148, 24u32, 7814625428281126761i64)?;
            ops::i32_store8(vm, 0, l148, 32u32, 111i32)?;
            ops::i32_store8(vm, 0, l148, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l148, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l148, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l148, 36u32, 120i32)?;
            ops::i32_store8(vm, 0, l148, 37u32, 112i32)?;
            ops::i32_store8(vm, 0, l148, 38u32, 114i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
            l149 = s_i32_3;
            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
            ops::i32_store(vm, 0, l149, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l149, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l149, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l149, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l149, 18u32, 115i32)?;
            ops::i32_store8(vm, 0, l149, 19u32, 105i32)?;
            ops::i32_store8(vm, 0, l149, 20u32, 111i32)?;
            ops::i32_store8(vm, 0, l149, 21u32, 110i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l148, l149, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l147, s_i32_2, host)?;
            l150 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l151 = s_i32_1;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 16u32, l142)?;
            ops::i32_store(vm, 0, l151, 20u32, l143)?;
            ops::i32_store(vm, 0, l151, 24u32, l145)?;
            ops::i32_store(vm, 0, l151, 28u32, l146)?;
            ops::i32_store(vm, 0, l151, 32u32, l150)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l140, l151, host)?;
            l152 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l153 = s_i32_0;
            ops::i32_store8(vm, 0, l153, 0u32, l136)?;
            ops::i32_store(vm, 0, l153, 4u32, l138)?;
            ops::i32_store(vm, 0, l153, 8u32, l139)?;
            ops::i32_store(vm, 0, l153, 12u32, l152)?;
            l154 = l153;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l154);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 6i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
    l155 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l155, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l155, l97, host)?;
    l156 = l135;
    s_i32_0 = ops::i32_load(vm, 0, l156, 0u32)?;
    l157 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
    l158 = s_i32_0;
    l159 = 0i32;
    'blk_15: {
        'blk_16: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l159, l158) != 0 {
                break 'blk_15;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l157, ops::i32_mul(l159, 4i32)), 0u32)?;
            l160 = s_i32_0;
            'blk_17: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l155, l160, host)?;
            }
            l159 = ops::i32_add(l159, 1i32);
            continue 'blk_16;
            break 'blk_16;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l155, s_i32_1, host)?;
    l161 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l155, host)?;
    l162 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
    l163 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
    l165 = l164;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l166 = s_i32_0;
    ops::i32_store8(vm, 0, l166, 0u32, l161)?;
    ops::i32_store(vm, 0, l166, 4u32, l162)?;
    ops::i32_store(vm, 0, l166, 8u32, l163)?;
    ops::i32_store(vm, 0, l166, 12u32, l165)?;
    l167 = l166;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l167);
    }

    #[inline(never)]
    pub fn f_a4818715fac1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l8, l2, l4, host)?;
    l9 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
    l10 = s_i64_0;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l4, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
    l11 = s_i32_6;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 23i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 23i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l11, 16u32, 8372038202826060915i64)?;
    ops::i64_store(vm, 0, l11, 24u32, 8104338719268171893i64)?;
    ops::i32_store8(vm, 0, l11, 32u32, 114i32)?;
    ops::i32_store8(vm, 0, l11, 33u32, 101i32)?;
    ops::i32_store8(vm, 0, l11, 34u32, 115i32)?;
    ops::i32_store8(vm, 0, l11, 35u32, 115i32)?;
    ops::i32_store8(vm, 0, l11, 36u32, 105i32)?;
    ops::i32_store8(vm, 0, l11, 37u32, 111i32)?;
    ops::i32_store8(vm, 0, l11, 38u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, l4, l5, l10, l3, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l13)?;
            ops::i32_store(vm, 0, l18, 4u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l19);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, l6, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l21)?;
            ops::i32_store(vm, 0, l26, 4u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l24)?;
            ops::i32_store(vm, 0, l26, 12u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l20, 8u32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
    l28 = s_i32_6;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l28, 16u32, 7310222235839850854i64)?;
    ops::i32_store8(vm, 0, l28, 24u32, 108i32)?;
    ops::i32_store8(vm, 0, l28, 25u32, 101i32)?;
    ops::i32_store8(vm, 0, l28, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l28, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l28, 28u32, 111i32)?;
    ops::i32_store8(vm, 0, l28, 29u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, l4, l5, l10, l3, l28, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l32 = l31;
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l30)?;
            ops::i32_store(vm, 0, l35, 4u32, l32)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l36);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, l4, l5, l3, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            l41 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l43 = s_i32_0;
            vm.memory_copy(0, 0, l43, l41, 28i32, host)?;
            ops::i64_store(vm, 0, l43, 0u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l43, l8, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 16u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l38)?;
            ops::i32_store(vm, 0, l46, 4u32, l40)?;
            ops::i32_store(vm, 0, l46, 8u32, l44)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, 0i32, host)?;
    l48 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l49 = s_i32_1;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l49, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l49, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l49, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l49, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l49, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l49, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
            l50 = s_i32_5;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l50, 16u32, 102i32)?;
            ops::i32_store8(vm, 0, l50, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l50, 18u32, 101i32)?;
            ops::i32_store8(vm, 0, l50, 19u32, 108i32)?;
            ops::i32_store8(vm, 0, l50, 20u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 10usize, l0, l48, l4, l5, l10, l50, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    l56 = l52;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    l57 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l53)?;
                    ops::i32_store(vm, 0, l58, 4u32, l55)?;
                    ops::i32_store(vm, 0, l58, 8u32, l56)?;
                    ops::i32_store(vm, 0, l58, 12u32, l57)?;
                    l59 = l58;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l59);
                } else {
                }
            }
            l60 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l62, 16u32, l61)?;
            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l62, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
            l63 = s_i32_0;
            l64 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l60)?;
            ops::i32_store(vm, 0, l67, 4u32, l63)?;
            ops::i32_store(vm, 0, l67, 8u32, l64)?;
            ops::i32_store(vm, 0, l67, 12u32, l66)?;
            l68 = l67;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l68);
        } else {
        }
    }
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l69 = s_i32_5;
    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
    ops::i32_store(vm, 0, l69, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l69, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l69, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l69, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l69, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l69, 19u32, 104i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 33i32, host)?;
    l70 = s_i32_6;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 17i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 17i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l70, 16u32, 7882815992864204146i64)?;
    ops::i64_store(vm, 0, l70, 24u32, 8461244959900855909i64)?;
    ops::i32_store8(vm, 0, l70, 32u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, l48, l4, l5, l10, l69, l70, host)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l72 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l75 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l71, 8u32)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store8(vm, 0, l77, 0u32, l72)?;
            ops::i32_store(vm, 0, l77, 4u32, l74)?;
            ops::i32_store(vm, 0, l77, 8u32, l75)?;
            ops::i32_store(vm, 0, l77, 12u32, l76)?;
            l78 = l77;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l78);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l71, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, l6, host)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
            l83 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l80)?;
            ops::i32_store(vm, 0, l85, 4u32, l82)?;
            ops::i32_store(vm, 0, l85, 8u32, l83)?;
            ops::i32_store(vm, 0, l85, 12u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l86);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l87 = s_i32_5;
    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
    ops::i32_store(vm, 0, l87, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l87, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l87, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l87, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l87, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l87, 19u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 10usize, l0, s_i32_1, l4, l5, l10, l87, host)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l90 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            l92 = l91;
            l93 = l89;
            s_i32_0 = ops::i32_load(vm, 0, l88, 8u32)?;
            l94 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store8(vm, 0, l95, 0u32, l90)?;
            ops::i32_store(vm, 0, l95, 4u32, l92)?;
            ops::i32_store(vm, 0, l95, 8u32, l93)?;
            ops::i32_store(vm, 0, l95, 12u32, l94)?;
            l96 = l95;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l96);
        } else {
        }
    }
    l97 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l98 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
    ops::i32_store(vm, 0, l99, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l99, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l99, 16u32, l98)?;
    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l99, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l79, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
    vm.deduct_1(host)?;
    l100 = s_i32_0;
    l101 = l89;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
    l103 = l102;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l104 = s_i32_0;
    ops::i32_store8(vm, 0, l104, 0u32, l97)?;
    ops::i32_store(vm, 0, l104, 4u32, l100)?;
    ops::i32_store(vm, 0, l104, 8u32, l101)?;
    ops::i32_store(vm, 0, l104, 12u32, l103)?;
    l105 = l104;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l105);
    }

    #[inline(never)]
    pub fn f_767f42f076e9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l8, 21u32, 119i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l8, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l9, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l9, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 19u32, 118i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l10, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l10, 17u32, 105i32)?;
                    ops::i32_store8(vm, 0, l10, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l10, 19u32, 99i32)?;
                    ops::i32_store8(vm, 0, l10, 20u32, 97i32)?;
                    ops::i32_store8(vm, 0, l10, 21u32, 115i32)?;
                    ops::i32_store8(vm, 0, l10, 22u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l10, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, host)?;
            l11 = s_i32_0;
            l12 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 1u32, l13)?;
            ops::i32_store(vm, 0, l17, 4u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l19 = s_i32_1;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l19, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l19, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l19, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l19, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l19, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l19, 21u32, 119i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l19, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l20, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l20, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l20, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l20, 19u32, 78i32)?;
            ops::i32_store8(vm, 0, l20, 20u32, 101i32)?;
            ops::i32_store8(vm, 0, l20, 21u32, 119i32)?;
            ops::i32_store8(vm, 0, l20, 22u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l20, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l21 = s_i32_1;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l21, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 7299900016535172211i64)?;
                    ops::i32_store8(vm, 0, l21, 24u32, 119i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l21, host)?;
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 4usize, l0, l1, l3, l4, l5, l6, host)?;
            l22 = s_i32_0;
            vm.deduct_1(host)?;
            l23 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l23)?;
            ops::i32_store8(vm, 0, l28, 1u32, l24)?;
            ops::i32_store(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l26)?;
            ops::i32_store(vm, 0, l28, 12u32, l27)?;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l29);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l30 = s_i32_1;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l30, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l30, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l30, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l30, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l30, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l30, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l30, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l31, 16u32, 119i32)?;
            ops::i32_store8(vm, 0, l31, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l31, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l31, 19u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l31, host)?;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, l1, l2, l3, l4, l5, l6, host)?;
            l32 = s_i32_0;
            l33 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l33)?;
            ops::i32_store8(vm, 0, l38, 1u32, l34)?;
            ops::i32_store(vm, 0, l38, 4u32, l35)?;
            ops::i32_store(vm, 0, l38, 8u32, l36)?;
            ops::i32_store(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l39);
        } else {
        }
    }
    l40 = 0i32;
    l41 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    l43 = l42;
    l44 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store8(vm, 0, l47, 0u32, l40)?;
    ops::i32_store8(vm, 0, l47, 1u32, l41)?;
    ops::i32_store(vm, 0, l47, 4u32, l43)?;
    ops::i32_store(vm, 0, l47, 8u32, l44)?;
    ops::i32_store(vm, 0, l47, 12u32, l46)?;
    l48 = l47;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_1e5063d4d120(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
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
    let mut l80: i64 = 0i64;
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
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, 1i64, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
    l6 = s_i32_2;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l6, 16u32, 8751655595870811508i64)?;
    ops::i32_store8(vm, 0, l6, 24u32, 112i32)?;
    ops::i32_store8(vm, 0, l6, 25u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l7, 16u32)?;
            l12 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l13 = s_i32_0;
            vm.memory_copy(0, 0, l13, l11, 28i32, host)?;
            ops::i64_store(vm, 0, l13, 0u32, l12)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l7, 24u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l8)?;
            ops::i32_store(vm, 0, l16, 4u32, l10)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l18 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 16u32)?;
    l19 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = l1;
            l24 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l25 = s_i32_0;
            vm.memory_copy(0, 0, l25, l23, 28i32, host)?;
            ops::i64_store(vm, 0, l25, 0u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 2838795405354805024i64)?;
            ops::i32_store8(vm, 0, l28, 32u32, 44i32)?;
            ops::i32_store8(vm, 0, l28, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l28, 34u32, 39i32)?;
            ops::i32_store8(vm, 0, l28, 35u32, 47i32)?;
            ops::i32_store8(vm, 0, l28, 36u32, 100i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 8390891550145261411i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 2318271057115373928i64)?;
            ops::i32_store8(vm, 0, l29, 32u32, 111i32)?;
            ops::i32_store8(vm, 0, l29, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l29, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l29, 36u32, 58i32)?;
            ops::i32_store8(vm, 0, l29, 37u32, 39i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l28, l29, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l30 = s_i32_2;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7019251881023990048i64)?;
            ops::i64_store(vm, 0, l30, 24u32, 8387498148128122228i64)?;
            ops::i32_store8(vm, 0, l30, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l30, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l30, 35u32, 116i32)?;
            ops::i32_store8(vm, 0, l30, 36u32, 117i32)?;
            ops::i32_store8(vm, 0, l30, 37u32, 112i32)?;
            ops::i32_store8(vm, 0, l30, 38u32, 108i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
            l31 = s_i32_3;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 6998705354682146917i64)?;
            ops::i32_store8(vm, 0, l31, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l31, 25u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, l31, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, s_i32_2, host)?;
            l32 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l18, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l18, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l33 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l34, 16u32, l32)?;
            ops::i32_store(vm, 0, l34, 20u32, l33)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l34, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l20)?;
            ops::i32_store(vm, 0, l36, 4u32, l22)?;
            ops::i32_store(vm, 0, l36, 8u32, l26)?;
            ops::i32_store(vm, 0, l36, 12u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l19, host)?;
    l38 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l38, 24u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l18, 24u32)?;
    'blk_3: {
        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l38, 32u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l18, 40u32)?;
            'blk_4: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.deduct_1(host)?;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            l42 = l1;
            l43 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l44 = s_i32_0;
            vm.memory_copy(0, 0, l44, l42, 28i32, host)?;
            ops::i64_store(vm, 0, l44, 0u32, l43)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l47, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l47, 24u32, 2838795405354805024i64)?;
            ops::i32_store8(vm, 0, l47, 32u32, 44i32)?;
            ops::i32_store8(vm, 0, l47, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l47, 34u32, 39i32)?;
            ops::i32_store8(vm, 0, l47, 35u32, 47i32)?;
            ops::i32_store8(vm, 0, l47, 36u32, 100i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l48 = s_i32_2;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l48, 16u32, 8390891550145261411i64)?;
            ops::i64_store(vm, 0, l48, 24u32, 2318271057115373928i64)?;
            ops::i32_store8(vm, 0, l48, 32u32, 111i32)?;
            ops::i32_store8(vm, 0, l48, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l48, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l48, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l48, 36u32, 58i32)?;
            ops::i32_store8(vm, 0, l48, 37u32, 39i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l47, l48, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l49 = s_i32_2;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 7307199665625391392i64)?;
            ops::i64_store(vm, 0, l49, 24u32, 7935457392621723748i64)?;
            ops::i32_store8(vm, 0, l49, 32u32, 111i32)?;
            ops::i32_store8(vm, 0, l49, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l49, 34u32, 119i32)?;
            ops::i32_store8(vm, 0, l49, 35u32, 104i32)?;
            ops::i32_store8(vm, 0, l49, 36u32, 105i32)?;
            ops::i32_store8(vm, 0, l49, 37u32, 116i32)?;
            ops::i32_store8(vm, 0, l49, 38u32, 101i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l50 = s_i32_3;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l50, 16u32, 7377213284440698995i64)?;
            ops::i64_store(vm, 0, l50, 24u32, 7813874495108834676i64)?;
            ops::i32_store8(vm, 0, l50, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l50, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l50, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l50, 35u32, 121i32)?;
            ops::i32_store8(vm, 0, l50, 36u32, 112i32)?;
            ops::i32_store8(vm, 0, l50, 37u32, 101i32)?;
            ops::i32_store8(vm, 0, l50, 38u32, 32i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l51 = s_i32_4;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l51, 16u32, 97i32)?;
            ops::i32_store8(vm, 0, l51, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l51, 18u32, 32i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l50, l51, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l49, s_i32_3, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, s_i32_2, host)?;
            l52 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l18, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l18, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l53 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l54, 16u32, l52)?;
            ops::i32_store(vm, 0, l54, 20u32, l53)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l46, l54, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l39)?;
            ops::i32_store(vm, 0, l56, 4u32, l41)?;
            ops::i32_store(vm, 0, l56, 8u32, l45)?;
            ops::i32_store(vm, 0, l56, 12u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l57);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
    l58 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l59 = s_i32_1;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l59, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l58, l59, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    l64 = l1;
                    l65 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l66 = s_i32_0;
                    vm.memory_copy(0, 0, l66, l64, 28i32, host)?;
                    ops::i64_store(vm, 0, l66, 0u32, l65)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l69, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l69, 24u32, 7791270486068978789i64)?;
                    ops::i32_store8(vm, 0, l69, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l69, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l69, 34u32, 116i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l70 = s_i32_2;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 8462954688905437984i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 7382933747339850851i64)?;
                    ops::i32_store8(vm, 0, l70, 32u32, 102i32)?;
                    ops::i32_store8(vm, 0, l70, 33u32, 105i32)?;
                    ops::i32_store8(vm, 0, l70, 34u32, 120i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l69, l70, host)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l71 = s_i32_2;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l71, 16u32, 7935468323496943904i64)?;
                    ops::i64_store(vm, 0, l71, 24u32, 2338621003135807087i64)?;
                    ops::i32_store8(vm, 0, l71, 32u32, 116i32)?;
                    ops::i32_store8(vm, 0, l71, 33u32, 117i32)?;
                    ops::i32_store8(vm, 0, l71, 34u32, 112i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
                    l72 = s_i32_3;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 2334395648803104108i64)?;
                    ops::i32_store8(vm, 0, l72, 24u32, 97i32)?;
                    ops::i32_store8(vm, 0, l72, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l72, 26u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l71, l72, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, s_i32_2, host)?;
                    l73 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l38, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l38, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l74 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l75, 16u32, l73)?;
                    ops::i32_store(vm, 0, l75, 20u32, l74)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l68, l75, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store8(vm, 0, l77, 0u32, l61)?;
                    ops::i32_store(vm, 0, l77, 4u32, l63)?;
                    ops::i32_store(vm, 0, l77, 8u32, l67)?;
                    ops::i32_store(vm, 0, l77, 12u32, l76)?;
                    l78 = l77;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l78);
                } else {
                }
            }
            l79 = l1;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
            l80 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l81 = s_i32_1;
            vm.memory_copy(0, 0, l81, l79, 28i32, host)?;
            ops::i64_store(vm, 0, l81, 0u32, l80)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_2;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l83 = s_i32_3;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 7596482355991768096i64)?;
            ops::i64_store(vm, 0, l83, 32u32, 8391086180584809844i64)?;
            ops::i64_store(vm, 0, l83, 40u32, 6998707544847053409i64)?;
            ops::i32_store8(vm, 0, l83, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l83, 49u32, 32i32)?;
            l84 = l83;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l2, l3, host)?;
            l85 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l86 = s_i32_3;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l86, 16u32, l84)?;
            ops::i32_store(vm, 0, l86, 20u32, l85)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l82, l86, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, l81, s_i32_2, l4, host)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l88 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    l90 = l89;
                    s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l87, 12u32)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l88)?;
                    ops::i32_store(vm, 0, l93, 4u32, l90)?;
                    ops::i32_store(vm, 0, l93, 8u32, l91)?;
                    ops::i32_store(vm, 0, l93, 12u32, l92)?;
                    l94 = l93;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l94);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 6i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, s_i64_0, host)?;
            l96 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l96, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l60, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l96, s_i32_1, host)?;
            l97 = l95;
            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
            l99 = s_i32_0;
            l100 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l100, l99) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l98, ops::i32_mul(l100, 4i32)), 0u32)?;
                    l101 = s_i32_0;
                    'blk_11: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l96, l101, host)?;
                    }
                    l100 = ops::i32_add(l100, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l96, s_i32_1, host)?;
            l102 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l96, host)?;
            l103 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
            l104 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            l106 = l105;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store8(vm, 0, l107, 0u32, l102)?;
            ops::i32_store(vm, 0, l107, 4u32, l103)?;
            ops::i32_store(vm, 0, l107, 8u32, l104)?;
            ops::i32_store(vm, 0, l107, 12u32, l106)?;
            l108 = l107;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l108);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l109 = s_i32_1;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l109, 16u32, 47i32)?;
    ops::i32_store8(vm, 0, l109, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l109, 18u32, 99i32)?;
    ops::i32_store8(vm, 0, l109, 19u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l58, l109, host)?;
    vm.deduct_1(host)?;
    l110 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l110, 0u32)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_0, host)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l112 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                    l114 = l113;
                    l115 = l1;
                    l116 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l117 = s_i32_0;
                    vm.memory_copy(0, 0, l117, l115, 28i32, host)?;
                    ops::i64_store(vm, 0, l117, 0u32, l116)?;
                    l118 = l117;
                    s_i32_0 = ops::i32_load(vm, 0, l111, 8u32)?;
                    l119 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store8(vm, 0, l120, 0u32, l112)?;
                    ops::i32_store(vm, 0, l120, 4u32, l114)?;
                    ops::i32_store(vm, 0, l120, 8u32, l118)?;
                    ops::i32_store(vm, 0, l120, 12u32, l119)?;
                    l121 = l120;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l121);
                } else {
                }
            }
            l122 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l123 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l124, 16u32, l123)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l124, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l111, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, s_i32_1, host)?;
            l125 = s_i32_0;
            l126 = l1;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
            l127 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l128 = s_i32_0;
            vm.memory_copy(0, 0, l128, l126, 28i32, host)?;
            ops::i64_store(vm, 0, l128, 0u32, l127)?;
            l129 = l128;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i32_store8(vm, 0, l132, 0u32, l122)?;
            ops::i32_store(vm, 0, l132, 4u32, l125)?;
            ops::i32_store(vm, 0, l132, 8u32, l129)?;
            ops::i32_store(vm, 0, l132, 12u32, l131)?;
            l133 = l132;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l133);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l134 = s_i32_1;
    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
    ops::i32_store(vm, 0, l134, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l134, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l134, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l58, l134, host)?;
    l135 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l136 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l137 = s_i32_0;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            l138 = l137;
            l139 = l1;
            l140 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l141 = s_i32_0;
            vm.memory_copy(0, 0, l141, l139, 28i32, host)?;
            ops::i64_store(vm, 0, l141, 0u32, l140)?;
            l142 = l141;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l143 = s_i32_0;
            ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
            ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l144 = s_i32_1;
            ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
            ops::i32_store(vm, 0, l144, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l144, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l144, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l144, 24u32, 2838795405354805024i64)?;
            ops::i32_store8(vm, 0, l144, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l144, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l144, 34u32, 114i32)?;
            ops::i32_store8(vm, 0, l144, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l144, 36u32, 39i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l145 = s_i32_2;
            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
            ops::i32_store(vm, 0, l145, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l145, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l145, 16u32, 8027793038118183983i64)?;
            ops::i64_store(vm, 0, l145, 24u32, 2827808041278665842i64)?;
            ops::i32_store8(vm, 0, l145, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l145, 33u32, 105i32)?;
            ops::i32_store8(vm, 0, l145, 34u32, 109i32)?;
            ops::i32_store8(vm, 0, l145, 35u32, 109i32)?;
            ops::i32_store8(vm, 0, l145, 36u32, 101i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l144, l145, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l146 = s_i32_2;
            ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
            ops::i32_store(vm, 0, l146, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l146, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l146, 16u32, 2340020664395721060i64)?;
            ops::i64_store(vm, 0, l146, 24u32, 8463425275436492385i64)?;
            ops::i32_store8(vm, 0, l146, 32u32, 112i32)?;
            ops::i32_store8(vm, 0, l146, 33u32, 108i32)?;
            ops::i32_store8(vm, 0, l146, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l146, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l146, 36u32, 116i32)?;
            ops::i32_store8(vm, 0, l146, 37u32, 121i32)?;
            ops::i32_store8(vm, 0, l146, 38u32, 112i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l147 = s_i32_3;
            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
            ops::i32_store(vm, 0, l147, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l147, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l147, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l147, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l147, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l147, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l147, 20u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l146, l147, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, s_i32_2, host)?;
            l148 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l38, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l38, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l149 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l150 = s_i32_1;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            ops::i32_store(vm, 0, l150, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l150, 16u32, l148)?;
            ops::i32_store(vm, 0, l150, 20u32, l149)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l143, l150, host)?;
            l151 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l152 = s_i32_0;
            ops::i32_store8(vm, 0, l152, 0u32, l136)?;
            ops::i32_store(vm, 0, l152, 4u32, l138)?;
            ops::i32_store(vm, 0, l152, 8u32, l142)?;
            ops::i32_store(vm, 0, l152, 12u32, l151)?;
            l153 = l152;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l153);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
    l154 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l154, 47i32, host)?;
    l155 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l156 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l157 = s_i32_0;
            ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
            l158 = l157;
            l159 = l1;
            l160 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l161 = s_i32_0;
            vm.memory_copy(0, 0, l161, l159, 28i32, host)?;
            ops::i64_store(vm, 0, l161, 0u32, l160)?;
            l162 = l161;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l163 = s_i32_0;
            ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
            ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l164 = s_i32_1;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l164, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l164, 24u32, 2334956330750470498i64)?;
            ops::i64_store(vm, 0, l164, 32u32, 8463425275436492385i64)?;
            ops::i64_store(vm, 0, l164, 40u32, 7309475734889000048i64)?;
            ops::i32_store8(vm, 0, l164, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l164, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l164, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l164, 51u32, 32i32)?;
            l165 = l164;
            s_i64_1 = ops::i64_load(vm, 0, l38, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l38, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l166 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l167 = s_i32_1;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l167, 16u32, l165)?;
            ops::i32_store(vm, 0, l167, 20u32, l166)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l163, l167, host)?;
            l168 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l169 = s_i32_0;
            ops::i32_store8(vm, 0, l169, 0u32, l156)?;
            ops::i32_store(vm, 0, l169, 4u32, l158)?;
            ops::i32_store(vm, 0, l169, 8u32, l162)?;
            ops::i32_store(vm, 0, l169, 12u32, l168)?;
            l170 = l169;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l170);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l38, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l38, 32u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l171 = s_i32_3;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
    ops::i32_store(vm, 0, l171, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l171, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l171, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l171, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l171, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l171, 19u32, 100i32)?;
    ops::i32_store8(vm, 0, l171, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l171, 21u32, 110i32)?;
    ops::i32_store8(vm, 0, l171, 22u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 23usize, l154, s_i64_1, s_i64_2, l171, host)?;
    l172 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
    'blk_16: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l173 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l174 = s_i32_0;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            l175 = l174;
            l176 = l1;
            l177 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l178 = s_i32_0;
            vm.memory_copy(0, 0, l178, l176, 28i32, host)?;
            ops::i64_store(vm, 0, l178, 0u32, l177)?;
            l179 = l178;
            l180 = l172;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l181 = s_i32_0;
            ops::i32_store8(vm, 0, l181, 0u32, l173)?;
            ops::i32_store(vm, 0, l181, 4u32, l175)?;
            ops::i32_store(vm, 0, l181, 8u32, l179)?;
            ops::i32_store(vm, 0, l181, 12u32, l180)?;
            l182 = l181;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l182);
        } else {
        }
    }
    l183 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l184 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l185 = s_i32_0;
    ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
    ops::i32_store(vm, 0, l185, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l185, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l185, 16u32, l184)?;
    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l185, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l154, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, s_i32_1, host)?;
    l186 = s_i32_0;
    l187 = l1;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
    l188 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l189 = s_i32_0;
    vm.memory_copy(0, 0, l189, l187, 28i32, host)?;
    ops::i64_store(vm, 0, l189, 0u32, l188)?;
    l190 = l189;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l191 = s_i32_0;
    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
    l192 = l191;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l193 = s_i32_0;
    ops::i32_store8(vm, 0, l193, 0u32, l183)?;
    ops::i32_store(vm, 0, l193, 4u32, l186)?;
    ops::i32_store(vm, 0, l193, 8u32, l190)?;
    ops::i32_store(vm, 0, l193, 12u32, l192)?;
    l194 = l193;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l194);
    }

}
