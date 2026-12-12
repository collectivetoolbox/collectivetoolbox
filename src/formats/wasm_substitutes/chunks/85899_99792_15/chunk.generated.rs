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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_15`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_6c6f1bce2029(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l3;
            l14 = 0i32;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l13)?;
            ops::i32_store8(vm, 0, l17, 4u32, l14)?;
            ops::i32_store8(vm, 0, l17, 5u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = l3;
            l20 = 1i32;
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l4, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l27 = l3;
                    l28 = 0i32;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 5u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                } else {
                }
            }
            l33 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                    'blk_8: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l35 = 1114112i64;
                            l36 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l37 = s_i32_2;
                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l34, 0i64, l37, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l33 = 1i32;
                        } else {
                        }
                    }
                } else {
                }
            }
            l38 = l3;
            l39 = 1i32;
            l40 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l38)?;
            ops::i32_store8(vm, 0, l43, 4u32, l39)?;
            ops::i32_store8(vm, 0, l43, 5u32, l40)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l44);
        } else {
        }
    }
    l45 = l3;
    l46 = 1i32;
    l47 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l45)?;
    ops::i32_store8(vm, 0, l50, 4u32, l46)?;
    ops::i32_store8(vm, 0, l50, 5u32, l47)?;
    ops::i32_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_916a1e6ffa42(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l5;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store8(vm, 0, l10, 5u32, l8)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 5u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l5;
            l13 = 1i32;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store8(vm, 0, l17, 5u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l18);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
    l19 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, l19, host)?;
    l20 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l2, l20, l23, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l24 = l5;
            l25 = 1i32;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l24)?;
            ops::i32_store8(vm, 0, l29, 4u32, l25)?;
            ops::i32_store8(vm, 0, l29, 5u32, l26)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l30);
        } else {
        }
    }
    l31 = ops::i64_add(l20, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l2, l31, host)?;
    l32 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l2, l32, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l34 = l5;
            l35 = 1i32;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l34)?;
            ops::i32_store8(vm, 0, l39, 4u32, l35)?;
            ops::i32_store8(vm, 0, l39, 5u32, l36)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l40);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, s_i64_1, host)?;
    l41 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_6: {
        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l42 = 1114112i64;
            l43 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l44 = s_i32_2;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l2, l41, l44, host)?;
            l45 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l45, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l45, s_i32_1, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l46 = l5;
                    l47 = 1i32;
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l51, 4u32, l47)?;
                    ops::i32_store8(vm, 0, l51, 5u32, l48)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l52);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, l2, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l5 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = l5;
            l55 = 0i32;
            l56 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l54)?;
            ops::i32_store8(vm, 0, l58, 4u32, l55)?;
            ops::i32_store8(vm, 0, l58, 5u32, l56)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_5 = ops::i32_load8_u(vm, 0, l53, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 9usize, l2, 1i64, l19, l31, l32, s_i32_5, host)?;
    l60 = s_i32_0;
    l61 = l5;
    l62 = 1i32;
    l63 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l66 = s_i32_0;
    ops::i32_store(vm, 0, l66, 0u32, l61)?;
    ops::i32_store8(vm, 0, l66, 4u32, l62)?;
    ops::i32_store8(vm, 0, l66, 5u32, l63)?;
    ops::i32_store(vm, 0, l66, 8u32, l65)?;
    l67 = l66;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_7ecd42fd9c64_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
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
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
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
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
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
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, 1i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store8(vm, 0, l9, 5u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l4;
            l12 = 1i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store8(vm, 0, l16, 5u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l19 = l4;
            l20 = 1i32;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    l26 = 1114112i64;
    l27 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_2;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, 0i64, l28, host)?;
    l29 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
    l30 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l30) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
            l31 = 8589934592i64;
            l32 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l33, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, s_i32_2, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l35 = l4;
                    l36 = 0i32;
                    l37 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l35)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l36)?;
                    ops::i32_store8(vm, 0, l39, 5u32, l37)?;
                    ops::i32_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
            l30 = s_i32_0;
        } else {
        }
    }
    'blk_7: {
        if l30 != 0 {
            l41 = l4;
            l42 = l1;
            l43 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l41;
            let __t1 = l42;
            let __t2 = l43;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 11usize, __t0, __t1, __t2);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
    l44 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
    l45 = s_i32_0;
    'blk_8: {
        if ops::i32_eqz(l44) != 0 {
            s_i32_0 = ops::i32_eqz(l45);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
            l46 = 8589934592i64;
            l47 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_1;
            ops::i64_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l48, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, s_i32_2, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = l4;
                            l51 = 0i32;
                            l52 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l54, 4u32, l51)?;
                            ops::i32_store8(vm, 0, l54, 5u32, l52)?;
                            ops::i32_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 5u32)?;
                    l44 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l44) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, s_i32_2, host)?;
                            l56 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
                            'blk_13: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l57 = l4;
                                    l58 = 0i32;
                                    l59 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store(vm, 0, l61, 0u32, l57)?;
                                    ops::i32_store8(vm, 0, l61, 4u32, l58)?;
                                    ops::i32_store8(vm, 0, l61, 5u32, l59)?;
                                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                                    l62 = l61;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 5u32)?;
                            l45 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    l63 = l18;
    'blk_14: {
        if l44 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l45;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, 1i64, host)?;
            l64 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, l64, l67, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l18, ops::i64_add(l64, 1i64), host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l69 = l4;
                            l70 = 1i32;
                            l71 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                            l73 = l72;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, l69)?;
                            ops::i32_store8(vm, 0, l74, 4u32, l70)?;
                            ops::i32_store8(vm, 0, l74, 5u32, l71)?;
                            ops::i32_store(vm, 0, l74, 8u32, l73)?;
                            l75 = l74;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l75));
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l68, 8u32)?;
                    l64 = s_i64_0;
                } else {
                    l64 = ops::i64_add(l64, 1i64);
                }
            }
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_19;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, l64, host)?;
                    l64 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    'blk_21: {
                        if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l76 = 1114112i64;
                            l77 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l78 = s_i32_2;
                            ops::i64_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, l64, l78, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            break 'blk_19;
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 14usize, l18, l64, s_i32_2, s_i32_3, host)?;
                    l64 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, l64, host)?;
            l64 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l79 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), 1i64);
            'blk_23: {
                if ops::i64_ge_u(l64, l79) != 0 {
                    l80 = l4;
                    l81 = 1i32;
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, l80)?;
                    ops::i32_store8(vm, 0, l85, 4u32, l81)?;
                    ops::i32_store8(vm, 0, l85, 5u32, l82)?;
                    ops::i32_store(vm, 0, l85, 8u32, l84)?;
                    l86 = l85;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                } else {
                }
            }
            l87 = l18;
            l88 = l64;
            l89 = l79;
            'blk_24: {
                if ops::i64_le_u(l88, l89) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l87, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l89, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    l90 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l87, l88, l89, host)?;
                    vm.deduct_1(host)?;
                    l91 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store8(vm, 0, l92, 0u32, l90)?;
                    ops::i32_store(vm, 0, l92, 4u32, l91)?;
                    s_i32_0 = l92;
                } else {
                    l93 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l94 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    l95 = l94;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store8(vm, 0, l96, 0u32, l93)?;
                    ops::i32_store(vm, 0, l96, 4u32, l95)?;
                    s_i32_0 = l96;
                }
            }
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 0u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = l98;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    s_i32_0 = l99;
                }
            }
            l63 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    l100 = ops::i64_extend_i32_u(s_i32_0);
    'blk_27: {
        if ops::i64_lt_u(l100, 6i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l101 = 1114112i64;
            l102 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l103 = s_i32_2;
            ops::i64_store(vm, 0, l103, 0u32, l101)?;
            ops::i64_store(vm, 0, l103, 8u32, l102)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, 0i64, l103, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l104 = 1114112i64;
                    l105 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l106 = s_i32_2;
                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, ops::i64_sub(l100, 1i64), l106, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l107 = 1114112i64;
                            l108 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l109 = s_i32_2;
                            ops::i64_store(vm, 0, l109, 0u32, l107)?;
                            ops::i64_store(vm, 0, l109, 8u32, l108)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, 1i64, l109, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l110 = l4;
            l111 = 1i32;
            l112 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            l114 = l113;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, l110)?;
            ops::i32_store8(vm, 0, l115, 4u32, l111)?;
            ops::i32_store8(vm, 0, l115, 5u32, l112)?;
            ops::i32_store(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l116));
        } else {
        }
    }
    l117 = 1114112i64;
    l118 = 0i64;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l119 = s_i32_2;
    ops::i64_store(vm, 0, l119, 0u32, l117)?;
    ops::i64_store(vm, 0, l119, 8u32, l118)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, 2i64, l119, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    l120 = ops::i32_eqz(s_i32_0);
    l121 = 3i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l63, 2i64, host)?;
    l122 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
            l123 = s_i32_0;
            'blk_32: {
                if l120 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l124 = l4;
                    l125 = 1i32;
                    l126 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                    l128 = l127;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store(vm, 0, l129, 0u32, l124)?;
                    ops::i32_store8(vm, 0, l129, 4u32, l125)?;
                    ops::i32_store8(vm, 0, l129, 5u32, l126)?;
                    ops::i32_store(vm, 0, l129, 8u32, l128)?;
                    l130 = l129;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l130));
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l123, 8u32)?;
            l121 = s_i64_0;
        } else {
            l131 = l4;
            l132 = 1i32;
            l133 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            l135 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, l131)?;
            ops::i32_store8(vm, 0, l136, 4u32, l132)?;
            ops::i32_store8(vm, 0, l136, 5u32, l133)?;
            ops::i32_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l63, l121, host)?;
    l138 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l63, l138, host)?;
    l139 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l139, 0u32)?;
    'blk_34: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l140 = l4;
            l141 = 1i32;
            l142 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l143 = s_i32_0;
            ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
            ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
            l144 = l143;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, l140)?;
            ops::i32_store8(vm, 0, l145, 4u32, l141)?;
            ops::i32_store8(vm, 0, l145, 5u32, l142)?;
            ops::i32_store(vm, 0, l145, 8u32, l144)?;
            l146 = l145;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l146));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l139, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l63, s_i64_1, host)?;
    l147 = s_i64_0;
    'blk_35: {
        if ops::i64_ge_u(l147, l100) != 0 {
            s_i32_0 = 1i32;
        } else {
            l148 = 1114112i64;
            l149 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l150 = s_i32_2;
            ops::i64_store(vm, 0, l150, 0u32, l148)?;
            ops::i64_store(vm, 0, l150, 8u32, l149)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, l147, l150, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_36: {
        if s_i32_0 != 0 {
            l151 = l4;
            l152 = 1i32;
            l153 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l154 = s_i32_0;
            ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
            ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
            l155 = l154;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l156 = s_i32_0;
            ops::i32_store(vm, 0, l156, 0u32, l151)?;
            ops::i32_store8(vm, 0, l156, 4u32, l152)?;
            ops::i32_store8(vm, 0, l156, 5u32, l153)?;
            ops::i32_store(vm, 0, l156, 8u32, l155)?;
            l157 = l156;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l157));
        } else {
        }
    }
    l158 = ops::i64_add(l147, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l63, l158, host)?;
    l159 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l63, l159, host)?;
    l160 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l160, 0u32)?;
    'blk_37: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l161 = l4;
            l162 = 1i32;
            l163 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l164 = s_i32_0;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            l165 = l164;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, l161)?;
            ops::i32_store8(vm, 0, l166, 4u32, l162)?;
            ops::i32_store8(vm, 0, l166, 5u32, l163)?;
            ops::i32_store(vm, 0, l166, 8u32, l165)?;
            l167 = l166;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l167));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l160, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l63, s_i64_1, host)?;
    l168 = s_i64_0;
    'blk_38: {
        if ops::i64_lt_u(l168, l100) != 0 {
            l169 = 1114112i64;
            l170 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l171 = s_i32_2;
            ops::i64_store(vm, 0, l171, 0u32, l169)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l171, 8u32, l170)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, l168, l171, host)?;
            l172 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l172, s_i32_1, host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l172, s_i32_1, host)?;
                }
            }
            'blk_40: {
                if s_i32_0 != 0 {
                    l173 = l4;
                    l174 = 1i32;
                    l175 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store(vm, 0, l178, 0u32, l173)?;
                    ops::i32_store8(vm, 0, l178, 4u32, l174)?;
                    ops::i32_store8(vm, 0, l178, 5u32, l175)?;
                    ops::i32_store(vm, 0, l178, 8u32, l177)?;
                    l179 = l178;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l179));
                } else {
                }
            }
        } else {
        }
    }
    l180 = l44;
    'blk_41: {
        if ops::i32_eqz(l180) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l4, l63, host)?;
            l181 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l181, 0u32)?;
            l4 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
            'blk_42: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l182 = l4;
                    l183 = 0i32;
                    l184 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                    l185 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l186 = s_i32_0;
                    ops::i32_store(vm, 0, l186, 0u32, l182)?;
                    ops::i32_store8(vm, 0, l186, 4u32, l183)?;
                    ops::i32_store8(vm, 0, l186, 5u32, l184)?;
                    ops::i32_store(vm, 0, l186, 8u32, l185)?;
                    l187 = l186;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l187));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 5u32)?;
            l180 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 21usize, l63, l121, l138, l158, l159, l180, host)?;
    l188 = s_i32_0;
    vm.deduct_1(host)?;
    l189 = l4;
    l190 = 1i32;
    l191 = l188;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l192 = s_i32_0;
    ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
    ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
    l193 = l192;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l194 = s_i32_0;
    ops::i32_store(vm, 0, l194, 0u32, l189)?;
    ops::i32_store8(vm, 0, l194, 4u32, l190)?;
    ops::i32_store8(vm, 0, l194, 5u32, l191)?;
    ops::i32_store(vm, 0, l194, 8u32, l193)?;
    l195 = l194;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l195));
    }

    #[inline(never)]
    pub fn f_7ecd42fd9c64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7ecd42fd9c64_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d07d096052e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    l4 = 2228224i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l7 = 3342335i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l9, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l0;
            l11 = 1i32;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l10)?;
            ops::i32_store8(vm, 0, l15, 4u32, l11)?;
            ops::i32_store8(vm, 0, l15, 5u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_6;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, 1i32, s_i32_2, 1i32, l1, 0i32, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = l21;
            l23 = 0i32;
            l24 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l22)?;
            ops::i32_store8(vm, 0, l26, 4u32, l23)?;
            ops::i32_store8(vm, 0, l26, 5u32, l24)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l33 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l33, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l33, host)?;
                        l34 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l35 = l21;
                                l36 = 0i32;
                                l37 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                l38 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l39 = s_i32_0;
                                ops::i32_store(vm, 0, l39, 0u32, l35)?;
                                ops::i32_store8(vm, 0, l39, 4u32, l36)?;
                                ops::i32_store8(vm, 0, l39, 5u32, l37)?;
                                ops::i32_store(vm, 0, l39, 8u32, l38)?;
                                l40 = l39;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l40);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l41 = l21;
                                l42 = 1i32;
                                l43 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l44 = s_i32_0;
                                ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                l45 = l44;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l46 = s_i32_0;
                                ops::i32_store(vm, 0, l46, 0u32, l41)?;
                                ops::i32_store8(vm, 0, l46, 4u32, l42)?;
                                ops::i32_store8(vm, 0, l46, 5u32, l43)?;
                                ops::i32_store(vm, 0, l46, 8u32, l45)?;
                                l47 = l46;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l47);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l32, 12u32)?;
                        s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l21, s_i32_1, s_i32_2, host)?;
                        l48 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l49 = l21;
                                l50 = 0i32;
                                l51 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l48, 12u32)?;
                                l52 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l53 = s_i32_0;
                                ops::i32_store(vm, 0, l53, 0u32, l49)?;
                                ops::i32_store8(vm, 0, l53, 4u32, l50)?;
                                ops::i32_store8(vm, 0, l53, 5u32, l51)?;
                                ops::i32_store(vm, 0, l53, 8u32, l52)?;
                                l54 = l53;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l54);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                        l55 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                        l56 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                        l57 = s_i32_0;
                        l58 = 0i32;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l58, l57) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
                                l59 = s_i32_0;
                                'blk_14: {
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l60, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l60, host)?;
                                            l61 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                                            l21 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    l62 = l21;
                                                    l63 = 0i32;
                                                    l64 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                                                    l65 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l66 = s_i32_0;
                                                    ops::i32_store(vm, 0, l66, 0u32, l62)?;
                                                    ops::i32_store8(vm, 0, l66, 4u32, l63)?;
                                                    ops::i32_store8(vm, 0, l66, 5u32, l64)?;
                                                    ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                                    l67 = l66;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l67);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                                                    l68 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                                                    'blk_18: {
                                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                            l69 = 1114112i64;
                                                            l70 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l71 = s_i32_2;
                                                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                                                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l68, 0i64, l71, host)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l68, 0i64, host)?;
                                                            l72 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
                                                            'blk_20: {
                                                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                                                                    l73 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                                                                    l68 = s_i32_0;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                                                                    l74 = s_i32_0;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l68, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l75 = l21;
                                                            l76 = 1i32;
                                                            l77 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l78 = s_i32_0;
                                                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                                            l79 = l78;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l80 = s_i32_0;
                                                            ops::i32_store(vm, 0, l80, 0u32, l75)?;
                                                            ops::i32_store8(vm, 0, l80, 4u32, l76)?;
                                                            ops::i32_store8(vm, 0, l80, 5u32, l77)?;
                                                            ops::i32_store(vm, 0, l80, 8u32, l79)?;
                                                            l81 = l80;
                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                            return Ok(l81);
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
                                l58 = ops::i32_add(l58, 1i32);
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                    } else {
                    }
                }
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l82 = l21;
    l83 = 1i32;
    l84 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
    l86 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l87 = s_i32_0;
    ops::i32_store(vm, 0, l87, 0u32, l82)?;
    ops::i32_store8(vm, 0, l87, 4u32, l83)?;
    ops::i32_store8(vm, 0, l87, 5u32, l84)?;
    ops::i32_store(vm, 0, l87, 8u32, l86)?;
    l88 = l87;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l88);
    }

    #[inline(never)]
    pub fn f_0ec4f2485b17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_3 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, l1, s_i32_3, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l7)?;
    ops::i32_store(vm, 0, l10, 20u32, l8)?;
    ops::i32_store(vm, 0, l10, 24u32, l9)?;
    l11 = l10;
    l12 = l11;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, l1, l16, host)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l18 = l4;
                        l19 = 0i32;
                        l20 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
                        l21 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l22 = s_i32_0;
                        ops::i32_store(vm, 0, l22, 0u32, l18)?;
                        ops::i32_store8(vm, 0, l22, 4u32, l19)?;
                        ops::i32_store8(vm, 0, l22, 5u32, l20)?;
                        ops::i32_store(vm, 0, l22, 8u32, l21)?;
                        l23 = l22;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l23);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                l24 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                l26 = s_i32_0;
                l27 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l27, l26) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
                        l28 = s_i32_0;
                        'blk_9: {
                            s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
                            l29 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l30 = l29;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l30);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 5u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l31 = l29;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l31);
                                } else {
                                }
                            }
                        }
                        l27 = ops::i32_add(l27, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l32 = l4;
    l33 = 1i32;
    l34 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l32)?;
    ops::i32_store8(vm, 0, l37, 4u32, l33)?;
    ops::i32_store8(vm, 0, l37, 5u32, l34)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_ba2c5fe48cac_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    let __t2 = l5;
    let __t3 = l6;
    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_ba2c5fe48cac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ba2c5fe48cac_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_87c198a9c8f7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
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
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_4;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_6 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, s_i32_2, 0i32, l4, 1i32, s_i32_6, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l6;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l16 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                l21 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l21, host)?;
                l22 = s_i32_0;
                l23 = 0i32;
                l24 = 0i64;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_5;
                        }
                        l25 = l24;
                        s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                        'blk_7: {
                            if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l26 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l15, l25, host)?;
                                l27 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l28 = s_i32_0;
                                ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                                ops::i32_store(vm, 0, l28, 4u32, l27)?;
                                s_i32_0 = l28;
                            } else {
                                l29 = 0i32;
                                l30 = 0i64;
                                l31 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l32 = s_i32_0;
                                ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                l33 = l32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l34 = s_i32_0;
                                ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                                ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                s_i32_0 = l34;
                            }
                        }
                        l35 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                l36 = s_i32_0;
                                s_i32_0 = l36;
                            } else {
                                break 'blk_5;
                            }
                        }
                        l37 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l37, l22, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                l23 = 1i32;
                                break 'blk_5;
                            } else {
                            }
                        }
                        l24 = ops::i64_add(l24, 1i64);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                'blk_10: {
                    if l23 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l15, l22, host)?;
                s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                s_i32_4 = ops::i32_load(vm, 0, l20, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_4, host)?;
                l38 = 1114112i64;
                l39 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l40 = s_i32_6;
                ops::i64_store(vm, 0, l40, 0u32, l38)?;
                ops::i64_store(vm, 0, l40, 8u32, l39)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l6, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l40, host)?;
                l41 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l42 = l6;
                        l43 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l44 = s_i32_0;
                        ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                        ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                        l45 = l44;
                        s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                        l46 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l47 = s_i32_0;
                        ops::i32_store(vm, 0, l47, 0u32, l42)?;
                        ops::i32_store8(vm, 0, l47, 4u32, l43)?;
                        ops::i32_store(vm, 0, l47, 8u32, l45)?;
                        ops::i32_store(vm, 0, l47, 12u32, l46)?;
                        l48 = l47;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l48);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                'blk_12: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                l49 = s_i32_0;
                l50 = 0i64;
                s_i32_1 = ops::i32_load(vm, 0, l49, 4u32)?;
                'blk_13: {
                    if ops::i64_lt_u(l50, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l51 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l49, l50, host)?;
                        l52 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l53 = s_i32_0;
                        ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                        ops::i32_store(vm, 0, l53, 4u32, l52)?;
                        s_i32_0 = l53;
                    } else {
                        l54 = 0i32;
                        l55 = 0i64;
                        l56 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l57 = s_i32_0;
                        ops::i64_store(vm, 0, l57, 0u32, l55)?;
                        ops::i64_store(vm, 0, l57, 8u32, l56)?;
                        l58 = l57;
                        l59 = 0i64;
                        l60 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l61 = s_i32_0;
                        ops::i64_store(vm, 0, l61, 0u32, l59)?;
                        ops::i64_store(vm, 0, l61, 8u32, l60)?;
                        l62 = l61;
                        l63 = 0i64;
                        l64 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l65 = s_i32_0;
                        ops::i64_store(vm, 0, l65, 0u32, l63)?;
                        ops::i64_store(vm, 0, l65, 8u32, l64)?;
                        l66 = l65;
                        l67 = 0i64;
                        l68 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l69 = s_i32_0;
                        ops::i64_store(vm, 0, l69, 0u32, l67)?;
                        ops::i64_store(vm, 0, l69, 8u32, l68)?;
                        l70 = l69;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l71 = s_i32_0;
                        ops::i32_store(vm, 0, l71, 0u32, l58)?;
                        ops::i32_store(vm, 0, l71, 4u32, l62)?;
                        ops::i32_store(vm, 0, l71, 8u32, l66)?;
                        ops::i32_store(vm, 0, l71, 12u32, l70)?;
                        l72 = l71;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l73 = s_i32_0;
                        ops::i32_store8(vm, 0, l73, 0u32, l54)?;
                        ops::i32_store(vm, 0, l73, 4u32, l72)?;
                        s_i32_0 = l73;
                    }
                }
                l74 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                        l75 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l75, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l76 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l76, host)?;
                'blk_15: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l6, l76, host)?;
                l77 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        l78 = l6;
                        l79 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l80 = s_i32_0;
                        ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                        l81 = l80;
                        s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                        l82 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l83 = s_i32_0;
                        ops::i32_store(vm, 0, l83, 0u32, l78)?;
                        ops::i32_store8(vm, 0, l83, 4u32, l79)?;
                        ops::i32_store(vm, 0, l83, 8u32, l81)?;
                        ops::i32_store(vm, 0, l83, 12u32, l82)?;
                        l84 = l83;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l84);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                l85 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
                vm.deduct_1(host)?;
                'blk_18: {
                    if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l86 = 1114112i64;
                        l87 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l88 = s_i32_2;
                        ops::i64_store(vm, 0, l88, 0u32, l86)?;
                        ops::i64_store(vm, 0, l88, 8u32, l87)?;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l85, 0i64, l88, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_19: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l89 = 1114112i64;
                l90 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l91 = s_i32_2;
                ops::i64_store(vm, 0, l91, 0u32, l89)?;
                ops::i64_store(vm, 0, l91, 8u32, l90)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l85, 1i64, l91, host)?;
                l92 = s_i32_0;
                l93 = 1114112i64;
                l94 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l95 = s_i32_2;
                ops::i64_store(vm, 0, l95, 0u32, l93)?;
                ops::i64_store(vm, 0, l95, 8u32, l94)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l85, 2i64, l95, host)?;
                l96 = s_i32_0;
                l97 = l21;
                l98 = l22;
                l99 = l92;
                l100 = l96;
                l101 = 0i32;
                l102 = 0i32;
                l103 = 0i32;
                l104 = 0i32;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l105 = s_i32_1;
                ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                l106 = l105;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l107 = s_i32_1;
                ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                l108 = l107;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                l109 = s_i32_1;
                ops::i32_store(vm, 0, l109, 0u32, l97)?;
                ops::i32_store(vm, 0, l109, 4u32, l98)?;
                ops::i32_store(vm, 0, l109, 8u32, l99)?;
                ops::i32_store(vm, 0, l109, 12u32, l100)?;
                ops::i32_store8(vm, 0, l109, 16u32, l101)?;
                ops::i32_store8(vm, 0, l109, 17u32, l102)?;
                ops::i32_store8(vm, 0, l109, 18u32, l103)?;
                ops::i32_store8(vm, 0, l109, 19u32, l104)?;
                ops::i32_store(vm, 0, l109, 20u32, l106)?;
                ops::i32_store(vm, 0, l109, 24u32, l108)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, l109, host)?;
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l110 = l6;
    l111 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l14, host)?;
    l112 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, l110)?;
    ops::i32_store8(vm, 0, l115, 4u32, l111)?;
    ops::i32_store(vm, 0, l115, 8u32, l112)?;
    ops::i32_store(vm, 0, l115, 12u32, l114)?;
    l116 = l115;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l116);
    }

    #[inline(never)]
    pub fn f_cc991a868f06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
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
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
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
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i64 = 0i64;
    let mut l203: i64 = 0i64;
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
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i64 = 0i64;
    let mut l247: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l5 = l0;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l3, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l13;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l15)?;
            ops::i32_store8(vm, 0, l20, 4u32, l16)?;
            ops::i32_store(vm, 0, l20, 8u32, l18)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l27 = s_i32_0;
    l28 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_5: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l32, host)?;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, -1i64, host)?;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l26, -1i64, host)?;
                l33 = 0i32;
                l34 = 0i64;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_6;
                        }
                        l35 = l34;
                        s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l36 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l27, l35, host)?;
                                l37 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l38 = s_i32_0;
                                ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                                ops::i32_store(vm, 0, l38, 4u32, l37)?;
                                s_i32_0 = l38;
                            } else {
                                l39 = 0i32;
                                l40 = 0i64;
                                l41 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l42 = s_i32_0;
                                ops::i64_store(vm, 0, l42, 0u32, l40)?;
                                ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                l43 = l42;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l44 = s_i32_0;
                                ops::i32_store8(vm, 0, l44, 0u32, l39)?;
                                ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                s_i32_0 = l44;
                            }
                        }
                        l45 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                l46 = s_i32_0;
                                s_i32_0 = l46;
                            } else {
                                break 'blk_6;
                            }
                        }
                        l47 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l47, l32, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l33 = 1i32;
                                break 'blk_6;
                            } else {
                            }
                        }
                        l34 = ops::i64_add(l34, 1i64);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
                'blk_11: {
                    if ops::i32_eqz(l33) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l32, host)?;
                    } else {
                    }
                }
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l48 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_12;
            }
            l49 = l48;
            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
            'blk_14: {
                if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l50 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l24, l49, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                    s_i32_0 = l52;
                } else {
                    l53 = 0i32;
                    l54 = 0i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l53)?;
                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                    s_i32_0 = l58;
                }
            }
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = l60;
                } else {
                    break 'blk_12;
                }
            }
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
            l62 = s_i32_0;
            l63 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l65 = s_i32_0;
            l66 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l66, l65) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                    l67 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l61, host)?;
                        'blk_19: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l62, l67, host)?;
                            } else {
                            }
                        }
                    }
                    l66 = ops::i32_add(l66, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
            'blk_20: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l62, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l69 = s_i32_0;
                    l70 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
                    l71 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                    l72 = s_i32_0;
                    l73 = 0i32;
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l73, l72) != 0 {
                                break 'blk_21;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l71, ops::i32_mul(l73, 4i32)), 0u32)?;
                            l74 = s_i32_0;
                            'blk_23: {
                                s_i32_1 = ops::i32_load(vm, 0, l74, 4u32)?;
                                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l13, s_i32_1, s_i32_2, 1i32, host)?;
                                l75 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l75, 4u32)?;
                                'blk_24: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l76 = l13;
                                        l77 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l78 = s_i32_0;
                                        ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                        ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                        l79 = l78;
                                        s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                                        l80 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l81 = s_i32_0;
                                        ops::i32_store(vm, 0, l81, 0u32, l76)?;
                                        ops::i32_store8(vm, 0, l81, 4u32, l77)?;
                                        ops::i32_store(vm, 0, l81, 8u32, l79)?;
                                        ops::i32_store(vm, 0, l81, 12u32, l80)?;
                                        l82 = l81;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l82);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l75, 5u32)?;
                                l83 = s_i32_0;
                                'blk_25: {
                                    if ops::i32_eqz(l83) != 0 {
                                        s_i32_1 = ops::i32_load(vm, 0, l74, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l13, s_i32_1, host)?;
                                        l84 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                                        l13 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                                        'blk_26: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l85 = l13;
                                                l86 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l87 = s_i32_0;
                                                ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                                ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                                l88 = l87;
                                                s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                                                l89 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l90 = s_i32_0;
                                                ops::i32_store(vm, 0, l90, 0u32, l85)?;
                                                ops::i32_store8(vm, 0, l90, 4u32, l86)?;
                                                ops::i32_store(vm, 0, l90, 8u32, l88)?;
                                                ops::i32_store(vm, 0, l90, 12u32, l89)?;
                                                l91 = l90;
                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                return Ok(l91);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l84, 5u32)?;
                                        l83 = s_i32_0;
                                    } else {
                                    }
                                }
                                'blk_27: {
                                    if l83 != 0 {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l69, l74, host)?;
                                    } else {
                                    }
                                }
                            }
                            l73 = ops::i32_add(l73, 1i32);
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l69, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l93 = s_i32_0;
                            l94 = l92;
                            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
                            l95 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                            l96 = s_i32_0;
                            l97 = 0i32;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l97, l96) != 0 {
                                        break 'blk_29;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l95, ops::i32_mul(l97, 4i32)), 0u32)?;
                                    l98 = s_i32_0;
                                    'blk_31: {
                                        s_i32_1 = ops::i32_load(vm, 0, l98, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l13, s_i32_1, host)?;
                                        l99 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
                                        l13 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
                                        'blk_32: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l100 = l13;
                                                l101 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l102 = s_i32_0;
                                                ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                                ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                                l103 = l102;
                                                s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                                                l104 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l105 = s_i32_0;
                                                ops::i32_store(vm, 0, l105, 0u32, l100)?;
                                                ops::i32_store8(vm, 0, l105, 4u32, l101)?;
                                                ops::i32_store(vm, 0, l105, 8u32, l103)?;
                                                ops::i32_store(vm, 0, l105, 12u32, l104)?;
                                                l106 = l105;
                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                return Ok(l106);
                                            } else {
                                            }
                                        }
                                        l107 = l98;
                                        s_i32_1 = ops::i32_load8_u(vm, 0, l99, 5u32)?;
                                        l108 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                        l109 = s_i32_1;
                                        vm.memory_copy(0, 0, l109, l107, 28i32, host)?;
                                        ops::i32_store8(vm, 0, l109, 16u32, l108)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l93, l109, host)?;
                                    }
                                    l97 = ops::i32_add(l97, 1i32);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l93, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                            l92 = s_i32_0;
                        } else {
                        }
                    }
                    l110 = l92;
                    s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                    l111 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
                    l112 = s_i32_0;
                    l113 = 0i32;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l113, l112) != 0 {
                                break 'blk_33;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l111, ops::i32_mul(l113, 4i32)), 0u32)?;
                            l114 = s_i32_0;
                            'blk_35: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l13, l114, host)?;
                                l115 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                'blk_36: {
                                    if s_i32_0 != 0 {
                                        l116 = l13;
                                        l117 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l118 = s_i32_0;
                                        ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                        ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                        l119 = l118;
                                        s_i32_0 = ops::i32_load(vm, 0, l115, 12u32)?;
                                        l120 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l121 = s_i32_0;
                                        ops::i32_store(vm, 0, l121, 0u32, l116)?;
                                        ops::i32_store8(vm, 0, l121, 4u32, l117)?;
                                        ops::i32_store(vm, 0, l121, 8u32, l119)?;
                                        ops::i32_store(vm, 0, l121, 12u32, l120)?;
                                        l122 = l121;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l122);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 0i32, host)?;
                                'blk_37: {
                                    if s_i32_0 != 0 {
                                        break 'blk_35;
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
                                l123 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                                l124 = ops::i64_extend_i32_u(s_i32_0);
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l23, l123, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l123, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                l125 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l22, l125, host)?;
                                'blk_38: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                        l126 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l126, l123, host)?;
                                        l127 = l48;
                                        'blk_39: {
                                            'blk_40: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(1i32) != 0 {
                                                    break 'blk_39;
                                                }
                                                l128 = l127;
                                                s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                'blk_41: {
                                                    if ops::i64_lt_u(l128, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l129 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l26, l128, host)?;
                                                        l130 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l131 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                                                        ops::i64_store(vm, 0, l131, 8u32, l130)?;
                                                        s_i32_0 = l131;
                                                    } else {
                                                        l132 = 0i32;
                                                        l133 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l134 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l134, 0u32, l132)?;
                                                        ops::i64_store(vm, 0, l134, 8u32, l133)?;
                                                        s_i32_0 = l134;
                                                    }
                                                }
                                                l135 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
                                                'blk_42: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l135, 8u32)?;
                                                        l136 = s_i64_0;
                                                        s_i64_0 = l136;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l137 = s_i64_0;
                                                'blk_43: {
                                                    if ops::i64_eq(l137, -1i64) != 0 {
                                                        break 'blk_39;
                                                    } else {
                                                    }
                                                }
                                                l138 = l137;
                                                s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                                                'blk_44: {
                                                    if ops::i64_lt_u(l138, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l139 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l23, l138, host)?;
                                                        l140 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l141 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l141, 0u32, l139)?;
                                                        ops::i32_store(vm, 0, l141, 4u32, l140)?;
                                                        s_i32_0 = l141;
                                                    } else {
                                                        l142 = 0i32;
                                                        l143 = 0i64;
                                                        l144 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l145 = s_i32_0;
                                                        ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                                        ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                                        l146 = l145;
                                                        l147 = 0i64;
                                                        l148 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l149 = s_i32_0;
                                                        ops::i64_store(vm, 0, l149, 0u32, l147)?;
                                                        ops::i64_store(vm, 0, l149, 8u32, l148)?;
                                                        l150 = l149;
                                                        l151 = 0i64;
                                                        l152 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l153 = s_i32_0;
                                                        ops::i64_store(vm, 0, l153, 0u32, l151)?;
                                                        ops::i64_store(vm, 0, l153, 8u32, l152)?;
                                                        l154 = l153;
                                                        l155 = 0i64;
                                                        l156 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l157 = s_i32_0;
                                                        ops::i64_store(vm, 0, l157, 0u32, l155)?;
                                                        ops::i64_store(vm, 0, l157, 8u32, l156)?;
                                                        l158 = l157;
                                                        l159 = 0i32;
                                                        l160 = 0i32;
                                                        l161 = 0i32;
                                                        l162 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l163 = s_i32_0;
                                                        ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                                                        ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                                                        l164 = l163;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l165 = s_i32_0;
                                                        ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                                                        ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                                                        l166 = l165;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l167 = s_i32_0;
                                                        ops::i32_store(vm, 0, l167, 0u32, l146)?;
                                                        ops::i32_store(vm, 0, l167, 4u32, l150)?;
                                                        ops::i32_store(vm, 0, l167, 8u32, l154)?;
                                                        ops::i32_store(vm, 0, l167, 12u32, l158)?;
                                                        ops::i32_store8(vm, 0, l167, 16u32, l159)?;
                                                        ops::i32_store8(vm, 0, l167, 17u32, l160)?;
                                                        ops::i32_store8(vm, 0, l167, 18u32, l161)?;
                                                        ops::i32_store8(vm, 0, l167, 19u32, l162)?;
                                                        ops::i32_store(vm, 0, l167, 20u32, l164)?;
                                                        ops::i32_store(vm, 0, l167, 24u32, l166)?;
                                                        l168 = l167;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l169 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l169, 0u32, l142)?;
                                                        ops::i32_store(vm, 0, l169, 4u32, l168)?;
                                                        s_i32_0 = l169;
                                                    }
                                                }
                                                l170 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
                                                'blk_45: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l170, 4u32)?;
                                                        l171 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l126, l171, host)?;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l172 = l127;
                                                s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                'blk_46: {
                                                    if ops::i64_lt_u(l172, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l173 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l25, l172, host)?;
                                                        l174 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l175 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l175, 0u32, l173)?;
                                                        ops::i64_store(vm, 0, l175, 8u32, l174)?;
                                                        s_i32_0 = l175;
                                                    } else {
                                                        l176 = 0i32;
                                                        l177 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l178 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l178, 0u32, l176)?;
                                                        ops::i64_store(vm, 0, l178, 8u32, l177)?;
                                                        s_i32_0 = l178;
                                                    }
                                                }
                                                l179 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
                                                'blk_47: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l179, 8u32)?;
                                                        l180 = s_i64_0;
                                                        s_i64_0 = l180;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l127 = s_i64_0;
                                                continue 'blk_40;
                                                break 'blk_40;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l126, host)?;
                                        l181 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l181, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l182 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l181, 4u32)?;
                                        l183 = ops::i64_extend_i32_u(s_i32_0);
                                        'blk_48: {
                                            'blk_49: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(ops::i64_gt_u(l183, 0i64)) != 0 {
                                                    break 'blk_48;
                                                }
                                                l183 = ops::i64_sub(l183, 1i64);
                                                l184 = l181;
                                                l185 = l183;
                                                s_i32_1 = ops::i32_load(vm, 0, l184, 4u32)?;
                                                'blk_50: {
                                                    if ops::i64_lt_u(l185, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l186 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l184, l185, host)?;
                                                        l187 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l188 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l188, 0u32, l186)?;
                                                        ops::i32_store(vm, 0, l188, 4u32, l187)?;
                                                        s_i32_0 = l188;
                                                    } else {
                                                        l189 = 0i32;
                                                        l190 = 0i64;
                                                        l191 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l192 = s_i32_0;
                                                        ops::i64_store(vm, 0, l192, 0u32, l190)?;
                                                        ops::i64_store(vm, 0, l192, 8u32, l191)?;
                                                        l193 = l192;
                                                        l194 = 0i64;
                                                        l195 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l196 = s_i32_0;
                                                        ops::i64_store(vm, 0, l196, 0u32, l194)?;
                                                        ops::i64_store(vm, 0, l196, 8u32, l195)?;
                                                        l197 = l196;
                                                        l198 = 0i64;
                                                        l199 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l200 = s_i32_0;
                                                        ops::i64_store(vm, 0, l200, 0u32, l198)?;
                                                        ops::i64_store(vm, 0, l200, 8u32, l199)?;
                                                        l201 = l200;
                                                        l202 = 0i64;
                                                        l203 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l204 = s_i32_0;
                                                        ops::i64_store(vm, 0, l204, 0u32, l202)?;
                                                        ops::i64_store(vm, 0, l204, 8u32, l203)?;
                                                        l205 = l204;
                                                        l206 = 0i32;
                                                        l207 = 0i32;
                                                        l208 = 0i32;
                                                        l209 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l210 = s_i32_0;
                                                        ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
                                                        ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
                                                        l211 = l210;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l212 = s_i32_0;
                                                        ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
                                                        ops::i32_store(vm, 0, l212, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l212, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
                                                        l213 = l212;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l214 = s_i32_0;
                                                        ops::i32_store(vm, 0, l214, 0u32, l193)?;
                                                        ops::i32_store(vm, 0, l214, 4u32, l197)?;
                                                        ops::i32_store(vm, 0, l214, 8u32, l201)?;
                                                        ops::i32_store(vm, 0, l214, 12u32, l205)?;
                                                        ops::i32_store8(vm, 0, l214, 16u32, l206)?;
                                                        ops::i32_store8(vm, 0, l214, 17u32, l207)?;
                                                        ops::i32_store8(vm, 0, l214, 18u32, l208)?;
                                                        ops::i32_store8(vm, 0, l214, 19u32, l209)?;
                                                        ops::i32_store(vm, 0, l214, 20u32, l211)?;
                                                        ops::i32_store(vm, 0, l214, 24u32, l213)?;
                                                        l215 = l214;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l216 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l216, 0u32, l189)?;
                                                        ops::i32_store(vm, 0, l216, 4u32, l215)?;
                                                        s_i32_0 = l216;
                                                    }
                                                }
                                                l217 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l217, 0u32)?;
                                                'blk_51: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l217, 4u32)?;
                                                        l218 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l182, l218, host)?;
                                                    } else {
                                                    }
                                                }
                                                continue 'blk_49;
                                                break 'blk_49;
                                            }
                                        }
                                        l219 = l13;
                                        l220 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l182, host)?;
                                        l221 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l222 = s_i32_0;
                                        ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                                        ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                                        l223 = l222;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l224 = s_i32_0;
                                        ops::i32_store(vm, 0, l224, 0u32, l219)?;
                                        ops::i32_store8(vm, 0, l224, 4u32, l220)?;
                                        ops::i32_store(vm, 0, l224, 8u32, l221)?;
                                        ops::i32_store(vm, 0, l224, 12u32, l223)?;
                                        l225 = l224;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l225);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l123, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, s_i32_1, host)?;
                                l226 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l226, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l226, 4u32)?;
                                'blk_52: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l227 = l13;
                                        l228 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l229 = s_i32_0;
                                        ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
                                        ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
                                        l230 = l229;
                                        s_i32_0 = ops::i32_load(vm, 0, l226, 12u32)?;
                                        l231 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l232 = s_i32_0;
                                        ops::i32_store(vm, 0, l232, 0u32, l227)?;
                                        ops::i32_store8(vm, 0, l232, 4u32, l228)?;
                                        ops::i32_store(vm, 0, l232, 8u32, l230)?;
                                        ops::i32_store(vm, 0, l232, 12u32, l231)?;
                                        l233 = l232;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l233);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l226, 8u32)?;
                                l234 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l234, 0u32)?;
                                l235 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l234, 4u32)?;
                                l236 = s_i32_0;
                                l237 = 0i32;
                                'blk_53: {
                                    'blk_54: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l237, l236) != 0 {
                                            break 'blk_53;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l235, ops::i32_mul(l237, 4i32)), 0u32)?;
                                        l238 = s_i32_0;
                                        'blk_55: {
                                            l239 = 0i32;
                                            l240 = 0i64;
                                            'blk_56: {
                                                'blk_57: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l240, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                        break 'blk_56;
                                                    }
                                                    l241 = l240;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    'blk_58: {
                                                        if ops::i64_lt_u(l241, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l242 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l27, l241, host)?;
                                                            l243 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l244 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l244, 0u32, l242)?;
                                                            ops::i32_store(vm, 0, l244, 4u32, l243)?;
                                                            s_i32_0 = l244;
                                                        } else {
                                                            l245 = 0i32;
                                                            l246 = 0i64;
                                                            l247 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l248 = s_i32_0;
                                                            ops::i64_store(vm, 0, l248, 0u32, l246)?;
                                                            ops::i64_store(vm, 0, l248, 8u32, l247)?;
                                                            l249 = l248;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l250 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l250, 0u32, l245)?;
                                                            ops::i32_store(vm, 0, l250, 4u32, l249)?;
                                                            s_i32_0 = l250;
                                                        }
                                                    }
                                                    l251 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l251, 0u32)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l251, 4u32)?;
                                                            l252 = s_i32_0;
                                                            s_i32_0 = l252;
                                                        } else {
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l253 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l253, l238, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            l239 = 1i32;
                                                            break 'blk_56;
                                                        } else {
                                                        }
                                                    }
                                                    l240 = ops::i64_add(l240, 1i64);
                                                    continue 'blk_57;
                                                    break 'blk_57;
                                                }
                                            }
                                            'blk_61: {
                                                if ops::i32_eqz(l239) != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l238, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l238, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, l48, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l26, l124, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l237 = ops::i32_add(l237, 1i32);
                                        continue 'blk_54;
                                        break 'blk_54;
                                    }
                                }
                            }
                            l113 = ops::i32_add(l113, 1i32);
                            continue 'blk_34;
                            break 'blk_34;
                        }
                    }
                } else {
                }
            }
            l48 = ops::i64_add(l48, 1i64);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l254 = l13;
    l255 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l256 = s_i32_0;
    ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
    ops::i32_store(vm, 0, l256, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l256, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
    l257 = l256;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l258 = s_i32_0;
    ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
    ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
    l259 = l258;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l260 = s_i32_0;
    ops::i32_store(vm, 0, l260, 0u32, l254)?;
    ops::i32_store8(vm, 0, l260, 4u32, l255)?;
    ops::i32_store(vm, 0, l260, 8u32, l257)?;
    ops::i32_store(vm, 0, l260, 12u32, l259)?;
    l261 = l260;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l261);
    }

    #[inline(never)]
    pub fn f_16513ea639b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l4;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l6)?;
            ops::i32_store8(vm, 0, l11, 4u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l15 = s_i32_0;
    l16 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                l24 = s_i32_0;
                l25 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l25, l24) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                        l26 = s_i32_0;
                        'blk_7: {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l26, host)?;
                            l27 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            l28 = s_i32_1;
                            l29 = l21;
                            l30 = l27;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l31 = s_i32_1;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l31, 16u32, l28)?;
                            ops::i32_store(vm, 0, l31, 20u32, l29)?;
                            ops::i32_store(vm, 0, l31, 24u32, l30)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l31, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l33 = l4;
                                    l34 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                    l36 = l35;
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l33)?;
                                    ops::i32_store8(vm, 0, l38, 4u32, l34)?;
                                    ops::i32_store(vm, 0, l38, 8u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 12u32, l37)?;
                                    l39 = l38;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                            l42 = s_i32_0;
                            l43 = 0i32;
                            'blk_9: {
                                'blk_10: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l43, l42) != 0 {
                                        break 'blk_9;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l41, ops::i32_mul(l43, 4i32)), 0u32)?;
                                    l44 = s_i32_0;
                                    'blk_11: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l44, host)?;
                                        'blk_12: {
                                            if s_i32_0 != 0 {
                                                break 'blk_11;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l13, l44, host)?;
                                        l13 = s_i32_0;
                                        s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                                        l45 = 1114112i64;
                                        l46 = 0i64;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l47 = s_i32_4;
                                        ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                        ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l44, host)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, 1i32, s_i32_2, 0i32, l47, 1i32, s_i32_6, host)?;
                                        l48 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                                        l4 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                                        'blk_13: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l49 = l4;
                                                l50 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l51 = s_i32_0;
                                                ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                                ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                                l52 = l51;
                                                s_i32_0 = ops::i32_load(vm, 0, l48, 12u32)?;
                                                l53 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l54 = s_i32_0;
                                                ops::i32_store(vm, 0, l54, 0u32, l49)?;
                                                ops::i32_store8(vm, 0, l54, 4u32, l50)?;
                                                ops::i32_store(vm, 0, l54, 8u32, l52)?;
                                                ops::i32_store(vm, 0, l54, 12u32, l53)?;
                                                l55 = l54;
                                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                return Ok(l55);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                                        l56 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                        l57 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                                        l58 = s_i32_0;
                                        l59 = 0i32;
                                        'blk_14: {
                                            'blk_15: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l59, l58) != 0 {
                                                    break 'blk_14;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l57, ops::i32_mul(l59, 4i32)), 0u32)?;
                                                l60 = s_i32_0;
                                                'blk_16: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                    l61 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l61, host)?;
                                                    'blk_17: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l61, host)?;
                                                    l62 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                                                    l4 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l63 = l4;
                                                            l64 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l65 = s_i32_0;
                                                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                                            l66 = l65;
                                                            s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                                                            l67 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l68 = s_i32_0;
                                                            ops::i32_store(vm, 0, l68, 0u32, l63)?;
                                                            ops::i32_store8(vm, 0, l68, 4u32, l64)?;
                                                            ops::i32_store(vm, 0, l68, 8u32, l66)?;
                                                            ops::i32_store(vm, 0, l68, 12u32, l67)?;
                                                            l69 = l68;
                                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                            return Ok(l69);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                                                    l70 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                                                    'blk_20: {
                                                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l71 = 1114112i64;
                                                    l72 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l73 = s_i32_2;
                                                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                                                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l70, 0i64, l73, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_1, host)?;
                                                    'blk_21: {
                                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l74 = 1114112i64;
                                                            l75 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l76 = s_i32_2;
                                                            ops::i64_store(vm, 0, l76, 0u32, l74)?;
                                                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l70, 2i64, l76, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                        }
                                                    }
                                                    'blk_22: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l77 = 1114112i64;
                                                    l78 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l79 = s_i32_2;
                                                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l70, 1i64, l79, host)?;
                                                    l80 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l80, host)?;
                                                    l81 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l81, host)?;
                                                    'blk_23: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l14, l81, host)?;
                                                    l14 = s_i32_0;
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l4, l81, s_i32_2, 1i32, host)?;
                                                    l82 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
                                                    l4 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 4u32)?;
                                                    'blk_24: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l83 = l4;
                                                            l84 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l85 = s_i32_0;
                                                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                                            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                                            l86 = l85;
                                                            s_i32_0 = ops::i32_load(vm, 0, l82, 8u32)?;
                                                            l87 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l88 = s_i32_0;
                                                            ops::i32_store(vm, 0, l88, 0u32, l83)?;
                                                            ops::i32_store8(vm, 0, l88, 4u32, l84)?;
                                                            ops::i32_store(vm, 0, l88, 8u32, l86)?;
                                                            ops::i32_store(vm, 0, l88, 12u32, l87)?;
                                                            l89 = l88;
                                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                            return Ok(l89);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 5u32)?;
                                                    l90 = s_i32_0;
                                                    'blk_25: {
                                                        if ops::i32_eqz(l90) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l4, l80, host)?;
                                                            l91 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                                            l4 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                                                            'blk_26: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l92 = l4;
                                                                    l93 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l94 = s_i32_0;
                                                                    vm.deduct_1(host)?;
                                                                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                                                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                                                    l95 = l94;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                                                                    l96 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l97 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l97, 0u32, l92)?;
                                                                    ops::i32_store8(vm, 0, l97, 4u32, l93)?;
                                                                    ops::i32_store(vm, 0, l97, 8u32, l95)?;
                                                                    ops::i32_store(vm, 0, l97, 12u32, l96)?;
                                                                    l98 = l97;
                                                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                                    return Ok(l98);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l91, 5u32)?;
                                                            l90 = s_i32_0;
                                                        } else {
                                                        }
                                                    }
                                                    'blk_27: {
                                                        if l90 != 0 {
                                                            l99 = l80;
                                                            vm.deduct_1(host)?;
                                                            l100 = l81;
                                                            l101 = l21;
                                                            l102 = l27;
                                                            l103 = 0i32;
                                                            l104 = 0i32;
                                                            l105 = 0i32;
                                                            l106 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l107 = s_i32_1;
                                                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                                            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                                            l108 = l107;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l109 = s_i32_1;
                                                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                                            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                                            l110 = l109;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                                            l111 = s_i32_1;
                                                            ops::i32_store(vm, 0, l111, 0u32, l99)?;
                                                            ops::i32_store(vm, 0, l111, 4u32, l100)?;
                                                            ops::i32_store(vm, 0, l111, 8u32, l101)?;
                                                            ops::i32_store(vm, 0, l111, 12u32, l102)?;
                                                            ops::i32_store8(vm, 0, l111, 16u32, l103)?;
                                                            ops::i32_store8(vm, 0, l111, 17u32, l104)?;
                                                            ops::i32_store8(vm, 0, l111, 18u32, l105)?;
                                                            ops::i32_store8(vm, 0, l111, 19u32, l106)?;
                                                            ops::i32_store(vm, 0, l111, 20u32, l108)?;
                                                            ops::i32_store(vm, 0, l111, 24u32, l110)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l15, l111, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                vm.deduct_1(host)?;
                                                l59 = ops::i32_add(l59, 1i32);
                                                continue 'blk_15;
                                                break 'blk_15;
                                            }
                                        }
                                    }
                                    l43 = ops::i32_add(l43, 1i32);
                                    continue 'blk_10;
                                    break 'blk_10;
                                }
                            }
                        }
                        l25 = ops::i32_add(l25, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l15, host)?;
    l112 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
    'blk_28: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l113 = l4;
            l114 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            l116 = l115;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            l118 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, l113)?;
            ops::i32_store8(vm, 0, l119, 4u32, l114)?;
            ops::i32_store(vm, 0, l119, 8u32, l116)?;
            ops::i32_store(vm, 0, l119, 12u32, l118)?;
            l120 = l119;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l120);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
    'blk_29: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l121 = s_i32_0;
            l122 = l112;
            s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
            l124 = s_i32_0;
            l125 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l125, l124) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l123, ops::i32_mul(l125, 4i32)), 0u32)?;
                    l126 = s_i32_0;
                    'blk_32: {
                        s_i32_1 = ops::i32_load(vm, 0, l126, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l4, s_i32_1, host)?;
                        l127 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                        'blk_33: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l128 = l4;
                                l129 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l130 = s_i32_0;
                                ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                l131 = l130;
                                s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                                l132 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l133 = s_i32_0;
                                ops::i32_store(vm, 0, l133, 0u32, l128)?;
                                ops::i32_store8(vm, 0, l133, 4u32, l129)?;
                                ops::i32_store(vm, 0, l133, 8u32, l131)?;
                                ops::i32_store(vm, 0, l133, 12u32, l132)?;
                                l134 = l133;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l134);
                            } else {
                            }
                        }
                        l135 = l126;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l127, 5u32)?;
                        l136 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                        l137 = s_i32_1;
                        vm.memory_copy(0, 0, l137, l135, 28i32, host)?;
                        ops::i32_store8(vm, 0, l137, 16u32, l136)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l121, l137, host)?;
                    }
                    l125 = ops::i32_add(l125, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l121, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l112 = s_i32_0;
        } else {
        }
    }
    l138 = l112;
    s_i32_0 = ops::i32_load(vm, 0, l138, 0u32)?;
    l139 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
    l140 = s_i32_0;
    l141 = 0i32;
    'blk_34: {
        'blk_35: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l141, l140) != 0 {
                break 'blk_34;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l139, ops::i32_mul(l141, 4i32)), 0u32)?;
            l142 = s_i32_0;
            'blk_36: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l4, l142, host)?;
                l143 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l143, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l143, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                'blk_37: {
                    if s_i32_0 != 0 {
                        l144 = l4;
                        l145 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l146 = s_i32_0;
                        ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                        ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                        l147 = l146;
                        s_i32_0 = ops::i32_load(vm, 0, l143, 12u32)?;
                        l148 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l149 = s_i32_0;
                        ops::i32_store(vm, 0, l149, 0u32, l144)?;
                        ops::i32_store8(vm, 0, l149, 4u32, l145)?;
                        ops::i32_store(vm, 0, l149, 8u32, l147)?;
                        ops::i32_store(vm, 0, l149, 12u32, l148)?;
                        l150 = l149;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l150);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l143, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_38: {
                    if s_i32_0 != 0 {
                        l151 = l4;
                        l152 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l143, 8u32)?;
                        l153 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                        l154 = s_i32_0;
                        ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                        ops::i32_store(vm, 0, l154, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l154, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l154, 16u32, l153)?;
                        l155 = l154;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l156 = s_i32_0;
                        ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                        ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                        l157 = l156;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l158 = s_i32_0;
                        ops::i32_store(vm, 0, l158, 0u32, l151)?;
                        ops::i32_store8(vm, 0, l158, 4u32, l152)?;
                        ops::i32_store(vm, 0, l158, 8u32, l155)?;
                        ops::i32_store(vm, 0, l158, 12u32, l157)?;
                        l159 = l158;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l159);
                    } else {
                    }
                }
            }
            l141 = ops::i32_add(l141, 1i32);
            continue 'blk_35;
            break 'blk_35;
        }
    }
    l160 = l4;
    l161 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l162 = s_i32_0;
    ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
    ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
    l163 = l162;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
    l165 = l164;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l166 = s_i32_0;
    ops::i32_store(vm, 0, l166, 0u32, l160)?;
    ops::i32_store8(vm, 0, l166, 4u32, l161)?;
    ops::i32_store(vm, 0, l166, 8u32, l163)?;
    ops::i32_store(vm, 0, l166, 12u32, l165)?;
    l167 = l166;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l167);
    }

    #[inline(never)]
    pub fn f_e66187f0f2d5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    l6 = l3;
    l7 = l1;
    l8 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
                l13 = s_i32_0;
                l14 = 1114112i64;
                l15 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l16 = s_i32_2;
                ops::i64_store(vm, 0, l16, 0u32, l14)?;
                ops::i64_store(vm, 0, l16, 8u32, l15)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l13, 0i64, l16, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                l18 = ops::i32_eq(s_i32_0, s_i32_1);
                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                l19 = ops::i32_eq(l17, s_i32_1);
                s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                l20 = ops::i32_eq(s_i32_0, s_i32_1);
                s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                'blk_4: {
                    if ops::i32_eq(l17, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(l17, s_i32_1);
                    }
                }
                l21 = s_i32_0;
                l22 = l7;
                'blk_5: {
                    if l18 != 0 {
                        s_i32_0 = l19;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, l7, 0i32, host)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                        'blk_7: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l24 = l23;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l24);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l23, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, s_i32_1, host)?;
                        l25 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l26 = l25;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l26);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                        l22 = s_i32_0;
                    } else {
                        'blk_9: {
                            if l20 != 0 {
                                s_i32_0 = l21;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, l7, 1i32, host)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                                l5 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
                                'blk_11: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l28 = l27;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l28);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                                l22 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l12, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 0i32, host)?;
                'blk_12: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l12, 19u32)?;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l12, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, l22, host)?;
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l12, 20u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, s_i32_1, l22, host)?;
                            }
                        }
                        l29 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                        'blk_14: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l30 = l29;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l30);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                        l7 = s_i32_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, l12, l22, l2, l6, host)?;
                        l31 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                        l32 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                        'blk_15: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l33 = l32;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l33);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                        l7 = s_i32_0;
                    }
                }
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l34 = l5;
    l35 = 1i32;
    l36 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_abb1c5ab1112(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l2;
    l6 = l1;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l10, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l10, 17u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                'blk_6: {
                                    if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
                'blk_7: {
                    if s_i32_0 != 0 {
                        l11 = l4;
                        l12 = 1i32;
                        l13 = 1i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l10, 19u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
                        l15 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
                        l16 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l17 = s_i32_0;
                        ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                        ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                        l18 = l17;
                        l19 = l5;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                        l20 = s_i32_0;
                        ops::i32_store(vm, 0, l20, 0u32, l11)?;
                        ops::i32_store8(vm, 0, l20, 4u32, l12)?;
                        ops::i32_store8(vm, 0, l20, 5u32, l13)?;
                        ops::i32_store8(vm, 0, l20, 6u32, l14)?;
                        ops::i32_store(vm, 0, l20, 8u32, l15)?;
                        ops::i32_store(vm, 0, l20, 12u32, l16)?;
                        ops::i32_store(vm, 0, l20, 16u32, l18)?;
                        ops::i32_store(vm, 0, l20, 20u32, l19)?;
                        l21 = l20;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l21);
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_8: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l23 = l4;
                    l24 = 0i32;
                    l25 = 0i32;
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                    l31 = s_i32_0;
                    l32 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l23)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l24)?;
                    ops::i32_store8(vm, 0, l33, 5u32, l25)?;
                    ops::i32_store8(vm, 0, l33, 6u32, l26)?;
                    ops::i32_store(vm, 0, l33, 8u32, l28)?;
                    ops::i32_store(vm, 0, l33, 12u32, l30)?;
                    ops::i32_store(vm, 0, l33, 16u32, l31)?;
                    ops::i32_store(vm, 0, l33, 20u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l5 = s_i32_0;
        } else {
        }
    }
    l35 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l37 = s_i32_0;
    l38 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l38, l37) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
            l39 = s_i32_0;
            'blk_12: {
                s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                'blk_13: {
                    if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, host)?;
                        l40 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 2i32, host)?;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                l41 = l4;
                                l42 = 0i32;
                                l43 = 0i32;
                                l44 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l45 = s_i32_0;
                                ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                l46 = l45;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                                ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                                l48 = l47;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                l49 = s_i32_0;
                                l50 = l5;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l51 = s_i32_0;
                                ops::i32_store(vm, 0, l51, 0u32, l41)?;
                                ops::i32_store8(vm, 0, l51, 4u32, l42)?;
                                ops::i32_store8(vm, 0, l51, 5u32, l43)?;
                                ops::i32_store8(vm, 0, l51, 6u32, l44)?;
                                ops::i32_store(vm, 0, l51, 8u32, l46)?;
                                ops::i32_store(vm, 0, l51, 12u32, l48)?;
                                ops::i32_store(vm, 0, l51, 16u32, l49)?;
                                ops::i32_store(vm, 0, l51, 20u32, l50)?;
                                l52 = l51;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l52);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l53 = l4;
                                l54 = 1i32;
                                l55 = 1i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 5u32)?;
                                l56 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                l57 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                l60 = l59;
                                l61 = l5;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l62 = s_i32_0;
                                ops::i32_store(vm, 0, l62, 0u32, l53)?;
                                ops::i32_store8(vm, 0, l62, 4u32, l54)?;
                                ops::i32_store8(vm, 0, l62, 5u32, l55)?;
                                ops::i32_store8(vm, 0, l62, 6u32, l56)?;
                                ops::i32_store(vm, 0, l62, 8u32, l57)?;
                                ops::i32_store(vm, 0, l62, 12u32, l58)?;
                                ops::i32_store(vm, 0, l62, 16u32, l60)?;
                                ops::i32_store(vm, 0, l62, 20u32, l61)?;
                                l63 = l62;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l63);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l38 = ops::i32_add(l38, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l64 = l4;
    l65 = 1i32;
    l66 = 0i32;
    l67 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    l71 = l70;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    l73 = l72;
    l74 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, l64)?;
    ops::i32_store8(vm, 0, l75, 4u32, l65)?;
    ops::i32_store8(vm, 0, l75, 5u32, l66)?;
    ops::i32_store8(vm, 0, l75, 6u32, l67)?;
    ops::i32_store(vm, 0, l75, 8u32, l69)?;
    ops::i32_store(vm, 0, l75, 12u32, l71)?;
    ops::i32_store(vm, 0, l75, 16u32, l73)?;
    ops::i32_store(vm, 0, l75, 20u32, l74)?;
    l76 = l75;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_c78c6696756c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    l6 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l1, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = l5;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l8)?;
            ops::i32_store8(vm, 0, l13, 4u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            l15 = 2i32;
            l16 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 5u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l19 = l5;
                    l20 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l20)?;
                    ops::i32_store(vm, 0, l24, 8u32, l21)?;
                    ops::i32_store(vm, 0, l24, 12u32, l23)?;
                    l25 = l24;
                    l26 = 1i32;
                    l27 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store8(vm, 0, l28, 4u32, l26)?;
                    ops::i32_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l29);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l7, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = l5;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l34)?;
                    ops::i32_store(vm, 0, l36, 12u32, l35)?;
                    l37 = l36;
                    l38 = 2i32;
                    l39 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l37)?;
                    ops::i32_store8(vm, 0, l40, 4u32, l38)?;
                    ops::i32_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l41);
                } else {
                }
            }
            l42 = l5;
            l43 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l42)?;
            ops::i32_store8(vm, 0, l47, 4u32, l43)?;
            ops::i32_store(vm, 0, l47, 8u32, l44)?;
            ops::i32_store(vm, 0, l47, 12u32, l46)?;
            l48 = l47;
            l49 = 1i32;
            l50 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l48)?;
            ops::i32_store8(vm, 0, l51, 4u32, l49)?;
            ops::i32_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, l1, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = l5;
            l55 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l54)?;
            ops::i32_store8(vm, 0, l59, 4u32, l55)?;
            ops::i32_store(vm, 0, l59, 8u32, l57)?;
            ops::i32_store(vm, 0, l59, 12u32, l58)?;
            l60 = l59;
            l61 = 2i32;
            l62 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l60)?;
            ops::i32_store8(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 5u32)?;
    l65 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l65, 0i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l66 = l5;
            l67 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l66)?;
            ops::i32_store8(vm, 0, l72, 4u32, l67)?;
            ops::i32_store(vm, 0, l72, 8u32, l69)?;
            ops::i32_store(vm, 0, l72, 12u32, l71)?;
            l73 = l72;
            l74 = 0i32;
            l75 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, l73)?;
            ops::i32_store8(vm, 0, l76, 4u32, l74)?;
            ops::i32_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l79 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
    l78 = l79;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l65, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            l78 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l80 = l81;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l65, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
                    l80 = s_i32_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
                    l82 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 4u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l83 = l5;
                            l84 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            l86 = l85;
                            s_i32_0 = ops::i32_load(vm, 0, l82, 8u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store(vm, 0, l88, 0u32, l83)?;
                            ops::i32_store8(vm, 0, l88, 4u32, l84)?;
                            ops::i32_store(vm, 0, l88, 8u32, l86)?;
                            ops::i32_store(vm, 0, l88, 12u32, l87)?;
                            l89 = l88;
                            l90 = 2i32;
                            l91 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, l89)?;
                            ops::i32_store8(vm, 0, l92, 4u32, l90)?;
                            ops::i32_store(vm, 0, l92, 8u32, l91)?;
                            l93 = l92;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l93);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 5u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l94 = l5;
                            l95 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l98, 16u32, 2338321913478411379i64)?;
                            ops::i64_store(vm, 0, l98, 24u32, 2334956331002456429i64)?;
                            ops::i64_store(vm, 0, l98, 32u32, 7152953590211110244i64)?;
                            ops::i32_store8(vm, 0, l98, 40u32, 115i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                            l99 = s_i32_1;
                            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                            ops::i32_store(vm, 0, l99, 4u32, 21i32)?;
                            ops::i32_store(vm, 0, l99, 8u32, 21i32)?;
                            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l99, 16u32, 2338053341507248964i64)?;
                            ops::i64_store(vm, 0, l99, 24u32, 7152953590211112549i64)?;
                            ops::i32_store8(vm, 0, l99, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l99, 33u32, 68i32)?;
                            ops::i32_store8(vm, 0, l99, 34u32, 99i32)?;
                            ops::i32_store8(vm, 0, l99, 35u32, 116i32)?;
                            ops::i32_store8(vm, 0, l99, 36u32, 102i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l98, l99, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l100 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l101 = s_i32_0;
                            ops::i32_store(vm, 0, l101, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l101, 4u32, l95)?;
                            ops::i32_store(vm, 0, l101, 8u32, l97)?;
                            ops::i32_store(vm, 0, l101, 12u32, l100)?;
                            l102 = l101;
                            l103 = 2i32;
                            l104 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, l102)?;
                            ops::i32_store8(vm, 0, l105, 4u32, l103)?;
                            ops::i32_store(vm, 0, l105, 8u32, l104)?;
                            l106 = l105;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l106);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
                    l80 = s_i32_0;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            l107 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l108 = s_i32_1;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 16u32, l107)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l5, l108, s_i32_2, host)?;
            l109 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l109, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l110 = l5;
                    l111 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                    l113 = l112;
                    s_i32_0 = ops::i32_load(vm, 0, l109, 12u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, l110)?;
                    ops::i32_store8(vm, 0, l115, 4u32, l111)?;
                    ops::i32_store(vm, 0, l115, 8u32, l113)?;
                    ops::i32_store(vm, 0, l115, 12u32, l114)?;
                    l116 = l115;
                    l117 = 2i32;
                    l118 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store(vm, 0, l119, 0u32, l116)?;
                    ops::i32_store8(vm, 0, l119, 4u32, l117)?;
                    ops::i32_store(vm, 0, l119, 8u32, l118)?;
                    l120 = l119;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l120);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l109, 8u32)?;
            l121 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
            'blk_12: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_13: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l5, host)?;
                            l122 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l123 = l5;
                                    l124 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l125 = s_i32_0;
                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    l126 = l125;
                                    s_i32_0 = ops::i32_load(vm, 0, l122, 12u32)?;
                                    l127 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l128 = s_i32_0;
                                    ops::i32_store(vm, 0, l128, 0u32, l123)?;
                                    ops::i32_store8(vm, 0, l128, 4u32, l124)?;
                                    ops::i32_store(vm, 0, l128, 8u32, l126)?;
                                    ops::i32_store(vm, 0, l128, 12u32, l127)?;
                                    l129 = l128;
                                    l130 = 2i32;
                                    l131 = l6;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l132 = s_i32_0;
                                    ops::i32_store(vm, 0, l132, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l132, 4u32, l130)?;
                                    ops::i32_store(vm, 0, l132, 8u32, l131)?;
                                    l133 = l132;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l133);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l122, 8u32)?;
                            l6 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_2, host)?;
                    l134 = s_i32_2;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l135 = s_i32_2;
                    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                    ops::i32_store(vm, 0, l135, 4u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l135, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 16u32, l134)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l5, l6, l135, s_i32_3, host)?;
                    l136 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l137 = l5;
                            l138 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l139 = s_i32_0;
                            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                            l140 = l139;
                            s_i32_0 = ops::i32_load(vm, 0, l136, 12u32)?;
                            l141 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store(vm, 0, l142, 0u32, l137)?;
                            ops::i32_store8(vm, 0, l142, 4u32, l138)?;
                            ops::i32_store(vm, 0, l142, 8u32, l140)?;
                            ops::i32_store(vm, 0, l142, 12u32, l141)?;
                            l143 = l142;
                            l144 = 2i32;
                            l145 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l146 = s_i32_0;
                            ops::i32_store(vm, 0, l146, 0u32, l143)?;
                            ops::i32_store8(vm, 0, l146, 4u32, l144)?;
                            ops::i32_store(vm, 0, l146, 8u32, l145)?;
                            l147 = l146;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l147);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l136, 8u32)?;
                    l121 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
            'blk_16: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l148 = l5;
                    l149 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                    ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                    l151 = l150;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 47i32, host)?;
                    l152 = s_i32_0;
                    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                    ops::i32_store(vm, 0, l152, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l152, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l152, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l152, 24u32, 5937265352018960485i64)?;
                    ops::i64_store(vm, 0, l152, 32u32, 8382078782883771168i64)?;
                    ops::i32_store8(vm, 0, l152, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l152, 41u32, 103i32)?;
                    ops::i32_store8(vm, 0, l152, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l152, 43u32, 76i32)?;
                    ops::i32_store8(vm, 0, l152, 44u32, 32i32)?;
                    ops::i32_store8(vm, 0, l152, 45u32, 51i32)?;
                    ops::i32_store8(vm, 0, l152, 46u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                    l153 = s_i32_1;
                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                    ops::i32_store(vm, 0, l153, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l153, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l153, 16u32, 7310593875233369955i64)?;
                    ops::i64_store(vm, 0, l153, 24u32, 7020675452245713010i64)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l153, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l153, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l153, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l153, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l153, 36u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l152, l153, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    l154 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, l148)?;
                    ops::i32_store8(vm, 0, l155, 4u32, l149)?;
                    ops::i32_store(vm, 0, l155, 8u32, l151)?;
                    ops::i32_store(vm, 0, l155, 12u32, l154)?;
                    l156 = l155;
                    l157 = 2i32;
                    l158 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l159 = s_i32_0;
                    ops::i32_store(vm, 0, l159, 0u32, l156)?;
                    ops::i32_store8(vm, 0, l159, 4u32, l157)?;
                    ops::i32_store(vm, 0, l159, 8u32, l158)?;
                    l160 = l159;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l160);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l5, l80, l121, l6, host)?;
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l161, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l162 = l5;
                    l163 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    l165 = l164;
                    s_i32_0 = ops::i32_load(vm, 0, l161, 8u32)?;
                    l166 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store(vm, 0, l167, 0u32, l162)?;
                    ops::i32_store8(vm, 0, l167, 4u32, l163)?;
                    ops::i32_store(vm, 0, l167, 8u32, l165)?;
                    ops::i32_store(vm, 0, l167, 12u32, l166)?;
                    l168 = l167;
                    l169 = 2i32;
                    l170 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, l168)?;
                    ops::i32_store8(vm, 0, l171, 4u32, l169)?;
                    ops::i32_store(vm, 0, l171, 8u32, l170)?;
                    l172 = l171;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l172);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l161, 8u32)?;
            l78 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l5, l2, l6, host)?;
    l173 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l173, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l173, 20u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l173, 4u32)?;
    vm.deduct_1(host)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l174 = l5;
            l175 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l176 = s_i32_0;
            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
            l177 = l176;
            s_i32_0 = ops::i32_load(vm, 0, l173, 16u32)?;
            l178 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l179 = s_i32_0;
            ops::i32_store(vm, 0, l179, 0u32, l174)?;
            ops::i32_store8(vm, 0, l179, 4u32, l175)?;
            ops::i32_store(vm, 0, l179, 8u32, l177)?;
            ops::i32_store(vm, 0, l179, 12u32, l178)?;
            l180 = l179;
            l181 = 2i32;
            l182 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l183 = s_i32_0;
            ops::i32_store(vm, 0, l183, 0u32, l180)?;
            ops::i32_store8(vm, 0, l183, 4u32, l181)?;
            ops::i32_store(vm, 0, l183, 8u32, l182)?;
            l184 = l183;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l184);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l173, 5u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l185 = l5;
            l186 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l187 = s_i32_0;
            ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
            ops::i32_store(vm, 0, l187, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l187, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
            l188 = l187;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l189 = s_i32_0;
            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
            ops::i32_store(vm, 0, l189, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l189, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l189, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l189, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l189, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l189, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l189, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l189, 42u32, 111i32)?;
            ops::i32_store8(vm, 0, l189, 43u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
            l190 = s_i32_1;
            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
            ops::i32_store(vm, 0, l190, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l190, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l190, 16u32, 7359007571194307958i64)?;
            ops::i32_store8(vm, 0, l190, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l190, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l190, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l190, 27u32, 100i32)?;
            ops::i32_store8(vm, 0, l190, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l189, l190, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
            l191 = s_i32_1;
            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
            ops::i32_store(vm, 0, l191, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l191, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l191, 16u32, 7310595060052029033i64)?;
            ops::i64_store(vm, 0, l191, 24u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l191, 32u32, 8390039475830484595i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l191, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l192 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l193 = s_i32_0;
            ops::i32_store(vm, 0, l193, 0u32, l185)?;
            ops::i32_store8(vm, 0, l193, 4u32, l186)?;
            ops::i32_store(vm, 0, l193, 8u32, l188)?;
            ops::i32_store(vm, 0, l193, 12u32, l192)?;
            l194 = l193;
            l195 = 2i32;
            l196 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, l194)?;
            ops::i32_store8(vm, 0, l197, 4u32, l195)?;
            ops::i32_store(vm, 0, l197, 8u32, l196)?;
            l198 = l197;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l198);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l5, l78, 0i32, host)?;
    l199 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l199, 4u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l200 = l5;
            l201 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l202 = s_i32_0;
            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
            ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
            l203 = l202;
            s_i32_0 = ops::i32_load(vm, 0, l199, 8u32)?;
            l204 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l205 = s_i32_0;
            ops::i32_store(vm, 0, l205, 0u32, l200)?;
            ops::i32_store8(vm, 0, l205, 4u32, l201)?;
            ops::i32_store(vm, 0, l205, 8u32, l203)?;
            ops::i32_store(vm, 0, l205, 12u32, l204)?;
            l206 = l205;
            l207 = 2i32;
            l208 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l209 = s_i32_0;
            ops::i32_store(vm, 0, l209, 0u32, l206)?;
            ops::i32_store8(vm, 0, l209, 4u32, l207)?;
            ops::i32_store(vm, 0, l209, 8u32, l208)?;
            l210 = l209;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l210);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l199, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l5, s_i32_1, host)?;
    l211 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l211, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l211, 4u32)?;
    'blk_21: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l212 = l5;
            l213 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l214 = s_i32_0;
            ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
            ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
            l215 = l214;
            s_i32_0 = ops::i32_load(vm, 0, l211, 8u32)?;
            l216 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l217 = s_i32_0;
            ops::i32_store(vm, 0, l217, 0u32, l212)?;
            ops::i32_store8(vm, 0, l217, 4u32, l213)?;
            ops::i32_store(vm, 0, l217, 8u32, l215)?;
            ops::i32_store(vm, 0, l217, 12u32, l216)?;
            l218 = l217;
            l219 = 2i32;
            l220 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l221 = s_i32_0;
            ops::i32_store(vm, 0, l221, 0u32, l218)?;
            ops::i32_store8(vm, 0, l221, 4u32, l219)?;
            ops::i32_store(vm, 0, l221, 8u32, l220)?;
            l222 = l221;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l222);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l173, 6u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l173, 12u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l211, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l5, s_i32_1, s_i32_2, host)?;
        } else {
            s_i32_1 = ops::i32_load(vm, 0, l173, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l211, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 22usize, l5, s_i32_1, s_i32_2, host)?;
        }
    }
    l223 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l223, 4u32)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l224 = l223;
            l225 = 2i32;
            l226 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l227 = s_i32_0;
            ops::i32_store(vm, 0, l227, 0u32, l224)?;
            ops::i32_store8(vm, 0, l227, 4u32, l225)?;
            ops::i32_store(vm, 0, l227, 8u32, l226)?;
            l228 = l227;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l228);
        } else {
        }
    }
    l229 = l223;
    l230 = 1i32;
    l231 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l232 = s_i32_0;
    ops::i32_store(vm, 0, l232, 0u32, l229)?;
    ops::i32_store8(vm, 0, l232, 4u32, l230)?;
    ops::i32_store(vm, 0, l232, 8u32, l231)?;
    l233 = l232;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l233);
    }

    #[inline(never)]
    pub fn f_a9b6c528ef41(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l3)?;
            ops::i32_store(vm, 0, l6, 20u32, l4)?;
            ops::i32_store(vm, 0, l6, 24u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 96i64, host)?;
    l8 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 8462087105527701343i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    l11 = 2228432i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 8i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 32i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 2i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 12i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(s_i32_1), host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 2i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l8, host)?;
    l14 = s_i32_0;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_67e42804af5f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l2;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    l6 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, l7, s_i32_2, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l4;
            l10 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l9)?;
            ops::i32_store8(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l13)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l19 = l4;
                            l20 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, l19)?;
                            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            l24 = l5;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, l23)?;
                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                            l26 = l25;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l26);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l5 = s_i32_0;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
            l27 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l28 = s_i32_2;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 16u32, l27)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, l28, s_i32_3, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l30 = l4;
                    l31 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l30)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l31)?;
                    ops::i32_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    l35 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l34)?;
                    ops::i32_store(vm, 0, l36, 4u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
            l17 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l38 = l4;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 5937265352018960485i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l40, 32u32, 7449363159240897581i64)?;
            ops::i32_store8(vm, 0, l40, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l40, 41u32, 76i32)?;
            ops::i32_store8(vm, 0, l40, 42u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l41 = s_i32_1;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7310593875233369955i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 8320773185300144242i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 8097879392240100724i64)?;
            ops::i64_store(vm, 0, l41, 40u32, 7526482966033408104i64)?;
            ops::i32_store8(vm, 0, l41, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l41, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l40, l41, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l38)?;
            ops::i32_store8(vm, 0, l43, 4u32, l39)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            l45 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, l1, l17, l5, host)?;
    l48 = s_i32_0;
    l49 = l48;
    l50 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, l49)?;
    ops::i32_store(vm, 0, l51, 4u32, l50)?;
    l52 = l51;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_30b0e72f81a7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l2;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    l6 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, l7, s_i32_2, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l4;
            l10 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l9)?;
            ops::i32_store8(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l13)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l19 = l4;
                            l20 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, l19)?;
                            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            l24 = l5;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, l23)?;
                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                            l26 = l25;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l26);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l5 = s_i32_0;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
            l27 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l28 = s_i32_2;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 16u32, l27)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, l28, s_i32_3, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l30 = l4;
                    l31 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l30)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l31)?;
                    ops::i32_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    l35 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l34)?;
                    ops::i32_store(vm, 0, l36, 4u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
            l17 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l38 = l4;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 5504919787791392869i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l40, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l40, 40u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l41 = s_i32_1;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7310593875233369955i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 8320773185300144242i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 8097879392240100724i64)?;
            ops::i64_store(vm, 0, l41, 40u32, 7526482966033408104i64)?;
            ops::i32_store8(vm, 0, l41, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l41, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l40, l41, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l38)?;
            ops::i32_store8(vm, 0, l43, 4u32, l39)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            l45 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, l1, l17, l5, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l49 = l48;
            l50 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l49)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            vm.deduct_1(host)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
    l54 = ops::i64_extend_i32_u(s_i32_0);
    'blk_8: {
        if ops::i64_ge_u(l54, 2i64) != 0 {
            vm.deduct_1(host)?;
            l55 = 1114112i64;
            l56 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_2;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l53, 0i64, l57, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l58 = 1114112i64;
                    l59 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_2;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l53, ops::i64_sub(l54, 1i64), l60, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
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
            s_i32_0 = 1i32;
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l53, host)?;
        }
    }
    vm.deduct_1(host)?;
    l61 = s_i32_0;
    'blk_11: {
        if ops::i32_eqz(l61) != 0 {
            l62 = l4;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l64, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l64, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l64, 32u32, 2338616625292667236i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
            l65 = s_i32_1;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l65, 16u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l65, 24u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l65, 32u32, 8030604369593581911i64)?;
            ops::i32_store8(vm, 0, l65, 40u32, 103i32)?;
            ops::i32_store8(vm, 0, l65, 41u32, 114i32)?;
            ops::i32_store8(vm, 0, l65, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l65, 43u32, 109i32)?;
            ops::i32_store8(vm, 0, l65, 44u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l65, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
            l66 = s_i32_1;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l66, 16u32, 3977304304081126440i64)?;
            ops::i64_store(vm, 0, l66, 24u32, 3618977790743031342i64)?;
            ops::i32_store8(vm, 0, l66, 32u32, 56i32)?;
            ops::i32_store8(vm, 0, l66, 33u32, 41i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l66, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l62)?;
            ops::i32_store8(vm, 0, l68, 4u32, l63)?;
            ops::i32_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            l70 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l69)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l72);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l53, host)?;
    l73 = s_i32_0;
    l74 = l73;
    l75 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l74)?;
    ops::i32_store(vm, 0, l76, 4u32, l75)?;
    l77 = l76;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_4531f2a49365(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_ge_u(l2, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l2, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_ne(l2, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_ne(l2, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l4 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_ge_u(l2, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l2, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l5);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_ge_u(l2, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l2, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_a3b157adb874(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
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
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 1i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l4)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114112i64;
    l17 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_2;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l19, host)?;
    l20 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l20, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l20, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l21 = 0i32;
            l22 = 0i64;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            l26 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l21)?;
            ops::i32_store(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(l20, s_i32_1) != 0 {
            l33 = ops::i64_add(l1, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l33, l3)) != 0 {
                        break 'blk_5;
                    }
                    l34 = 1114112i64;
                    l35 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l36 = s_i32_2;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l33, l36, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            l37 = 0i32;
                            l38 = 0i64;
                            l39 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            l42 = ops::i64_add(l33, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, l41)?;
                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                            l44 = l43;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            l46 = l45;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, l37)?;
                            ops::i32_store(vm, 0, l47, 4u32, l44)?;
                            ops::i32_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l48);
                        } else {
                        }
                    }
                    l33 = ops::i64_add(l33, 1i64);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l49 = 2i32;
            l50 = 0i64;
            l51 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l57, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l57, 24u32, 3329057541406802976i64)?;
            ops::i64_store(vm, 0, l57, 32u32, 2320532699852522542i64)?;
            ops::i64_store(vm, 0, l57, 40u32, 7214900135215393122i64)?;
            ops::i64_store(vm, 0, l57, 48u32, 7881706605830567009i64)?;
            ops::i32_store8(vm, 0, l57, 56u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l57, host)?;
            l58 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l49)?;
            ops::i32_store(vm, 0, l59, 4u32, l56)?;
            ops::i32_store(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l60);
        } else {
        }
    }
    l61 = 0i32;
    l62 = 0i32;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l20, s_i32_1) != 0 {
            l61 = 260i32;
            l62 = 261i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l20, s_i32_1) != 0 {
                    l61 = 6i32;
                    l62 = 7i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eq(l20, s_i32_1) != 0 {
                            l61 = 310i32;
                            l62 = 311i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_11: {
                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                    l61 = 559i32;
                                    l62 = 560i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_12: {
                                        if ops::i32_eq(l20, s_i32_1) != 0 {
                                            l61 = 2215i32;
                                            l62 = 2216i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_13: {
                                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                                    l61 = 511i32;
                                                    l62 = 512i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_14: {
                                                        if ops::i32_eq(l20, s_i32_1) != 0 {
                                                            l61 = 390i32;
                                                            l62 = 391i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_15: {
                                                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                                                    l61 = 393i32;
                                                                    l62 = 394i32;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_16: {
                                                                        if ops::i32_eq(l20, s_i32_1) != 0 {
                                                                            l61 = 395i32;
                                                                            l62 = 396i32;
                                                                        } else {
                                                                            l63 = 1i32;
                                                                            l64 = 0i64;
                                                                            l65 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l66 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l66, 0u32, l64)?;
                                                                            ops::i64_store(vm, 0, l66, 8u32, l65)?;
                                                                            l67 = l66;
                                                                            l68 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l69 = s_i32_0;
                                                                            vm.deduct_1(host)?;
                                                                            ops::i32_store(vm, 0, l69, 0u32, l67)?;
                                                                            ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                                                            l70 = l69;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l71 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                                            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                                            l72 = l71;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                            l73 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l73, 0u32, l63)?;
                                                                            ops::i32_store(vm, 0, l73, 4u32, l70)?;
                                                                            ops::i32_store(vm, 0, l73, 8u32, l72)?;
                                                                            l74 = l73;
                                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                            return Ok(l74);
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
    l75 = 1i64;
    l76 = ops::i64_add(l1, 1i64);
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l76, l3) != 0 {
                    s_i32_0 = ops::i64_gt_u(l75, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            l77 = 1114112i64;
            l78 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l79 = s_i32_2;
            ops::i64_store(vm, 0, l79, 0u32, l77)?;
            ops::i64_store(vm, 0, l79, 8u32, l78)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l76, l79, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l80 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_20: {
                if ops::i32_eq(l80, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l80, s_i32_1);
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l81 = ops::i64_add(l76, 1i64);
                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_22: {
                        if ops::i32_eq(l80, s_i32_1) != 0 {
                            'blk_23: {
                                if ops::i64_lt_u(l81, l3) != 0 {
                                    l82 = 1114112i64;
                                    l83 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l84 = s_i32_2;
                                    ops::i64_store(vm, 0, l84, 0u32, l82)?;
                                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l81, l84, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l76 = ops::i64_add(l76, 3i64);
                        } else {
                            l76 = ops::i64_add(l76, 2i64);
                        }
                    }
                    'blk_25: {
                        if ops::i64_gt_u(l76, l3) != 0 {
                            l85 = 2i32;
                            l86 = 0i64;
                            l87 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l88 = s_i32_0;
                            ops::i64_store(vm, 0, l88, 0u32, l86)?;
                            ops::i64_store(vm, 0, l88, 8u32, l87)?;
                            l89 = l88;
                            l90 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l91 = s_i32_0;
                            ops::i32_store(vm, 0, l91, 0u32, l89)?;
                            ops::i64_store(vm, 0, l91, 8u32, l90)?;
                            l92 = l91;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                            l93 = s_i32_0;
                            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                            ops::i32_store(vm, 0, l93, 4u32, 35i32)?;
                            ops::i32_store(vm, 0, l93, 8u32, 35i32)?;
                            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l93, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l93, 24u32, 2334395545444115744i64)?;
                            ops::i64_store(vm, 0, l93, 32u32, 7358993273063698025i64)?;
                            ops::i64_store(vm, 0, l93, 40u32, 7022836284501352818i64)?;
                            ops::i32_store8(vm, 0, l93, 48u32, 108i32)?;
                            ops::i32_store8(vm, 0, l93, 49u32, 117i32)?;
                            ops::i32_store8(vm, 0, l93, 50u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l93, host)?;
                            l94 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l95 = s_i32_0;
                            ops::i32_store(vm, 0, l95, 0u32, l85)?;
                            ops::i32_store(vm, 0, l95, 4u32, l92)?;
                            ops::i32_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l96);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_26: {
                        if ops::i32_eq(l80, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_27: {
                                if ops::i32_eq(l61, s_i32_1) != 0 {
                                    l97 = 2i32;
                                    l98 = 0i64;
                                    l99 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l100 = s_i32_0;
                                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                    l101 = l100;
                                    l102 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store(vm, 0, l103, 0u32, l101)?;
                                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                                    l104 = l103;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l105, 16u32, 7309449274987998805i64)?;
                                    ops::i64_store(vm, 0, l105, 24u32, 3474019277248667748i64)?;
                                    ops::i64_store(vm, 0, l105, 32u32, 2334382385932429600i64)?;
                                    ops::i32_store8(vm, 0, l105, 40u32, 108i32)?;
                                    ops::i32_store8(vm, 0, l105, 41u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l105, 42u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l105, 43u32, 101i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l106 = s_i32_1;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l106, 16u32, 8461244959900328306i64)?;
                                    ops::i32_store8(vm, 0, l106, 24u32, 101i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l105, l106, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l107 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, l97)?;
                                    ops::i32_store(vm, 0, l108, 4u32, l104)?;
                                    ops::i32_store(vm, 0, l108, 8u32, l107)?;
                                    l109 = l108;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l109);
                                } else {
                                }
                            }
                            l110 = ops::i64_add(l76, 1i64);
                            l111 = 0i32;
                            'blk_28: {
                                'blk_29: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l110, l3)) != 0 {
                                        break 'blk_28;
                                    }
                                    l112 = 1114112i64;
                                    l113 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l114 = s_i32_2;
                                    ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                    ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l110, l114, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l115 = s_i32_0;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_30: {
                                        if ops::i32_eq(l115, s_i32_1) != 0 {
                                            l110 = ops::i64_add(l110, 2i64);
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_31: {
                                                if ops::i32_eq(l115, s_i32_1) != 0 {
                                                    l110 = ops::i64_add(l110, 1i64);
                                                    l111 = 1i32;
                                                    break 'blk_28;
                                                } else {
                                                    l110 = ops::i64_add(l110, 1i64);
                                                }
                                            }
                                        }
                                    }
                                    continue 'blk_29;
                                    break 'blk_29;
                                }
                            }
                            'blk_32: {
                                if ops::i32_eqz(l111) != 0 {
                                    l116 = 2i32;
                                    l117 = 0i64;
                                    l118 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l119 = s_i32_0;
                                    ops::i64_store(vm, 0, l119, 0u32, l117)?;
                                    ops::i64_store(vm, 0, l119, 8u32, l118)?;
                                    l120 = l119;
                                    l121 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l122 = s_i32_0;
                                    ops::i32_store(vm, 0, l122, 0u32, l120)?;
                                    ops::i64_store(vm, 0, l122, 8u32, l121)?;
                                    l123 = l122;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l124 = s_i32_0;
                                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                                    ops::i32_store(vm, 0, l124, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l124, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l124, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l124, 24u32, 2334102057711398432i64)?;
                                    ops::i64_store(vm, 0, l124, 32u32, 3327650184000725828i64)?;
                                    ops::i32_store8(vm, 0, l124, 40u32, 68i32)?;
                                    ops::i32_store8(vm, 0, l124, 41u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l124, 42u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l124, 43u32, 50i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                                    l125 = s_i32_1;
                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                    ops::i32_store(vm, 0, l125, 4u32, 10i32)?;
                                    ops::i32_store(vm, 0, l125, 8u32, 10i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l125, 16u32, 8243122689105998134i64)?;
                                    ops::i32_store8(vm, 0, l125, 24u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l125, 25u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l124, l125, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l126 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l127 = s_i32_0;
                                    ops::i32_store(vm, 0, l127, 0u32, l116)?;
                                    ops::i32_store(vm, 0, l127, 4u32, l123)?;
                                    ops::i32_store(vm, 0, l127, 8u32, l126)?;
                                    l128 = l127;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l128);
                                } else {
                                }
                            }
                            l76 = l110;
                        } else {
                            'blk_33: {
                                if ops::i32_eq(l80, l61) != 0 {
                                    l75 = ops::i64_add(l75, 1i64);
                                } else {
                                    'blk_34: {
                                        if ops::i32_eq(l80, l62) != 0 {
                                            l75 = ops::i64_sub(l75, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l76 = ops::i64_add(l76, 1i64);
                        }
                    }
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_35: {
        if ops::i64_gt_u(l75, 0i64) != 0 {
            l129 = 2i32;
            l130 = 0i64;
            l131 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l132 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l132, 0u32, l130)?;
            ops::i64_store(vm, 0, l132, 8u32, l131)?;
            l133 = l132;
            l134 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l135 = s_i32_0;
            ops::i32_store(vm, 0, l135, 0u32, l133)?;
            ops::i64_store(vm, 0, l135, 8u32, l134)?;
            l136 = l135;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
            l137 = s_i32_0;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l137, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l137, 24u32, 2334102027345487392i64)?;
            ops::i64_store(vm, 0, l137, 32u32, 8026294581038178678i64)?;
            ops::i32_store8(vm, 0, l137, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l137, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l137, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l137, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l137, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l137, 45u32, 101i32)?;
            ops::i32_store8(vm, 0, l137, 46u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l137, host)?;
            l138 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l139 = s_i32_0;
            ops::i32_store(vm, 0, l139, 0u32, l129)?;
            ops::i32_store(vm, 0, l139, 4u32, l136)?;
            ops::i32_store(vm, 0, l139, 8u32, l138)?;
            l140 = l139;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l140);
        } else {
        }
    }
    l141 = 0i32;
    l142 = 0i64;
    l143 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l144 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l144, 0u32, l142)?;
    ops::i64_store(vm, 0, l144, 8u32, l143)?;
    l145 = l144;
    l146 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, l145)?;
    ops::i64_store(vm, 0, l147, 8u32, l146)?;
    l148 = l147;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l149 = s_i32_0;
    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
    l150 = l149;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l151 = s_i32_0;
    ops::i32_store(vm, 0, l151, 0u32, l141)?;
    ops::i32_store(vm, 0, l151, 4u32, l148)?;
    ops::i32_store(vm, 0, l151, 8u32, l150)?;
    l152 = l151;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l152);
    }

    #[inline(never)]
    pub fn f_9f13c30259fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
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
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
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
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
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
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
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
    l5 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l6 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = l5;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8319108854100224288i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 2338340626399456873i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l12, 48u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store8(vm, 0, l14, 4u32, l8)?;
            ops::i32_store(vm, 0, l14, 8u32, l10)?;
            ops::i64_store(vm, 0, l14, 16u32, l11)?;
            ops::i32_store(vm, 0, l14, 24u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114112i64;
    l17 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_3;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, l18, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, s_i32_2, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = l5;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            l24 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l20)?;
            ops::i32_store8(vm, 0, l26, 4u32, l21)?;
            ops::i32_store(vm, 0, l26, 8u32, l23)?;
            ops::i64_store(vm, 0, l26, 16u32, l24)?;
            ops::i32_store(vm, 0, l26, 24u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = l5;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l33, 32u32, 3611996045403299955i64)?;
            ops::i64_store(vm, 0, l33, 40u32, 3611996045634844725i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 13i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 7881706585693632821i64)?;
            ops::i32_store8(vm, 0, l34, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l34, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l34, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l34, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l34, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l35 = s_i32_1;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 7308895112555032419i64)?;
            ops::i32_store8(vm, 0, l35, 24u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l35, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l28)?;
            ops::i32_store8(vm, 0, l37, 4u32, l29)?;
            ops::i32_store(vm, 0, l37, 8u32, l31)?;
            ops::i64_store(vm, 0, l37, 16u32, l32)?;
            ops::i32_store(vm, 0, l37, 24u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l38);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l5, l1, l6, l3, 1i32, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l40);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, 0i64, host)?;
    l41 = s_i32_0;
    l42 = l41;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l43 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l39, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l44 = l5;
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    l47 = l46;
                    l48 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 8746398594471190892i64)?;
                    ops::i64_store(vm, 0, l49, 24u32, 7310021098310300192i64)?;
                    ops::i32_store8(vm, 0, l49, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l49, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l49, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l49, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l50 = s_i32_1;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 6566359772972345715i64)?;
                    ops::i32_store8(vm, 0, l50, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l50, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l50, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l50, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l50, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l49, l50, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
                    l51 = s_i32_1;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 7887324063362735463i64)?;
                    ops::i32_store8(vm, 0, l51, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l51, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l51, 26u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l51, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, l44)?;
                    ops::i32_store8(vm, 0, l53, 4u32, l45)?;
                    ops::i32_store(vm, 0, l53, 8u32, l47)?;
                    ops::i64_store(vm, 0, l53, 16u32, l48)?;
                    ops::i32_store(vm, 0, l53, 24u32, l52)?;
                    l54 = l53;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l54);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l55 = s_i32_0;
            l56 = l5;
            l57 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            l60 = l2;
            l61 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l62 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l62, 0u32, l56)?;
            ops::i32_store8(vm, 0, l62, 4u32, l57)?;
            ops::i32_store(vm, 0, l62, 8u32, l59)?;
            ops::i64_store(vm, 0, l62, 16u32, l60)?;
            ops::i32_store(vm, 0, l62, 24u32, l61)?;
            l63 = l62;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l63);
        }
    }
    l64 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l39, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l6 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l65 = l5;
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            l69 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l70, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l70, 24u32, 3330470413848495136i64)?;
            ops::i64_store(vm, 0, l70, 32u32, 2321945572294214702i64)?;
            ops::i64_store(vm, 0, l70, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l70, 48u32, 114i32)?;
            ops::i32_store8(vm, 0, l70, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l70, 50u32, 105i32)?;
            ops::i32_store8(vm, 0, l70, 51u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l71 = s_i32_1;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l71, 16u32, 7022007265769122848i64)?;
            ops::i32_store8(vm, 0, l71, 24u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l70, l71, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l72 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, l65)?;
            ops::i32_store8(vm, 0, l73, 4u32, l66)?;
            ops::i32_store(vm, 0, l73, 8u32, l68)?;
            ops::i64_store(vm, 0, l73, 16u32, l69)?;
            ops::i32_store(vm, 0, l73, 24u32, l72)?;
            l74 = l73;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l74);
        } else {
        }
    }
    l75 = 1114112i64;
    l76 = 0i64;
    vm.deduct_1(host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_3;
    ops::i64_store(vm, 0, l77, 0u32, l75)?;
    ops::i64_store(vm, 0, l77, 8u32, l76)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, l77, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, s_i32_2, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l79 = l5;
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            l83 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l79)?;
            ops::i32_store8(vm, 0, l85, 4u32, l80)?;
            ops::i32_store(vm, 0, l85, 8u32, l82)?;
            ops::i64_store(vm, 0, l85, 16u32, l83)?;
            ops::i32_store(vm, 0, l85, 24u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l86);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 5u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l87 = l5;
            l88 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            l91 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l92, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l92, 32u32, 7814980523677524083i64)?;
            ops::i64_store(vm, 0, l92, 40u32, 8312273157258944633i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 6998696519749169780i64)?;
            ops::i32_store8(vm, 0, l93, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l93, 25u32, 103i32)?;
            ops::i32_store8(vm, 0, l93, 26u32, 117i32)?;
            ops::i32_store8(vm, 0, l93, 27u32, 109i32)?;
            ops::i32_store8(vm, 0, l93, 28u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l92, l93, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l94, 16u32, 8245922028362691694i64)?;
            ops::i64_store(vm, 0, l94, 24u32, 4122256148613308517i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l94, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, l87)?;
            ops::i32_store8(vm, 0, l96, 4u32, l88)?;
            ops::i32_store(vm, 0, l96, 8u32, l90)?;
            ops::i64_store(vm, 0, l96, 16u32, l91)?;
            ops::i32_store(vm, 0, l96, 24u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l97);
        } else {
        }
    }
    l98 = ops::i64_add(l6, 1i64);
    l99 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
            l100 = 1114112i64;
            l101 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_2;
            ops::i64_store(vm, 0, l102, 0u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l64, ops::i64_sub(ops::i64_extend_i32_u(s_i32_1), 1i64), l102, host)?;
            l103 = s_i32_0;
            vm.deduct_1(host)?;
            l104 = 10i64;
            l105 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_2;
            ops::i64_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, l103, l106, host)?;
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l108 = l5;
                    l109 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    l112 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                    l113 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l114, 4u32, l109)?;
                    ops::i32_store(vm, 0, l114, 8u32, l111)?;
                    ops::i64_store(vm, 0, l114, 16u32, l112)?;
                    ops::i32_store(vm, 0, l114, 24u32, l113)?;
                    l115 = l114;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l115);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 5u32)?;
            l99 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l116 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l116, l64, host)?;
    'blk_12: {
        if ops::i32_eqz(l99) != 0 {
            l117 = 10i64;
            l118 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_1;
            ops::i64_store(vm, 0, l119, 0u32, l117)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l119, 8u32, l118)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l116, l119, host)?;
        } else {
        }
    }
    l120 = l5;
    l121 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l116, host)?;
    l122 = s_i32_0;
    l123 = l98;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l124 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
    ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
    l125 = l124;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l126 = s_i32_0;
    ops::i32_store(vm, 0, l126, 0u32, l120)?;
    ops::i32_store8(vm, 0, l126, 4u32, l121)?;
    ops::i32_store(vm, 0, l126, 8u32, l122)?;
    ops::i64_store(vm, 0, l126, 16u32, l123)?;
    ops::i32_store(vm, 0, l126, 24u32, l125)?;
    l127 = l126;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l127);
    }

    #[inline(never)]
    pub fn f_9cf2fcd80b2e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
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
    let mut l39: i32 = 0i32;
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
    let mut l57: i64 = 0i64;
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
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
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
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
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
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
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
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
    l7 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l8 = l6;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 8675375877332951414i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 7957695011165139568i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l8)?;
            ops::i32_store8(vm, 0, l15, 4u32, l9)?;
            ops::i32_store(vm, 0, l15, 8u32, l11)?;
            ops::i64_store(vm, 0, l15, 16u32, l12)?;
            ops::i32_store(vm, 0, l15, 24u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
        }
    }
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l7, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l7, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l22 = s_i32_0;
            l23 = l1;
            l24 = l7;
            s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
            l25 = s_i64_0;
            'blk_3: {
                if ops::i64_le_u(l24, l25) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l25, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l26 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l23, l24, l25, host)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                } else {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                    l34 = s_i32_0;
                    l35 = l6;
                    l36 = 1i32;
                    l37 = l34;
                    s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                    l38 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l35)?;
                    ops::i32_store8(vm, 0, l41, 4u32, l36)?;
                    ops::i32_store(vm, 0, l41, 8u32, l37)?;
                    ops::i64_store(vm, 0, l41, 16u32, l38)?;
                    ops::i32_store(vm, 0, l41, 24u32, l40)?;
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                } else {
                    l43 = l6;
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    l47 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l48, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l48, 24u32, 8511913682519814758i64)?;
                    ops::i64_store(vm, 0, l48, 32u32, 7596573254445526113i64)?;
                    ops::i32_store8(vm, 0, l48, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l48, 41u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l48, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, l43)?;
                    ops::i32_store8(vm, 0, l50, 4u32, l44)?;
                    ops::i32_store(vm, 0, l50, 8u32, l46)?;
                    ops::i64_store(vm, 0, l50, 16u32, l47)?;
                    ops::i32_store(vm, 0, l50, 24u32, l49)?;
                    l51 = l50;
                    vm.deduct_1(host)?;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l51));
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                    l52 = s_i32_0;
                    l53 = l6;
                    l54 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    l57 = l2;
                    l58 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, l53)?;
                    ops::i32_store8(vm, 0, l59, 4u32, l54)?;
                    ops::i32_store(vm, 0, l59, 8u32, l56)?;
                    ops::i64_store(vm, 0, l59, 16u32, l57)?;
                    ops::i32_store(vm, 0, l59, 24u32, l58)?;
                    l60 = l59;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
                } else {
                }
            }
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l62 = l6;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            l66 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l62)?;
            ops::i32_store8(vm, 0, l68, 4u32, l63)?;
            ops::i32_store(vm, 0, l68, 8u32, l65)?;
            ops::i64_store(vm, 0, l68, 16u32, l66)?;
            ops::i32_store(vm, 0, l68, 24u32, l67)?;
            l69 = l68;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l69));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 5u32)?;
    l70 = s_i32_0;
    l71 = 0i32;
    'blk_8: {
        if ops::i32_eqz(l70) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
            l72 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l73 = l6;
                    l74 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    l77 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, l73)?;
                    ops::i32_store8(vm, 0, l79, 4u32, l74)?;
                    ops::i32_store(vm, 0, l79, 8u32, l76)?;
                    ops::i64_store(vm, 0, l79, 16u32, l77)?;
                    ops::i32_store(vm, 0, l79, 24u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l80));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 5u32)?;
            l70 = s_i32_0;
            l71 = 1i32;
        } else {
        }
    }
    'blk_10: {
        if l70 != 0 {
            l81 = l6;
            vm.deduct_1(host)?;
            l82 = l1;
            l83 = l2;
            l84 = l7;
            l85 = l71;
            l86 = l3;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t0 = l81;
            let __t1 = l82;
            let __t2 = l83;
            let __t3 = l84;
            let __t4 = l85;
            let __t5 = l86;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3, __t4, __t5);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
    l87 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l87, 4u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l88 = l6;
            l89 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            l92 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, l88)?;
            ops::i32_store8(vm, 0, l94, 4u32, l89)?;
            ops::i32_store(vm, 0, l94, 8u32, l91)?;
            ops::i64_store(vm, 0, l94, 16u32, l92)?;
            ops::i32_store(vm, 0, l94, 24u32, l93)?;
            l95 = l94;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l95));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l87, 5u32)?;
    l96 = s_i32_0;
    'blk_12: {
        if ops::i32_eqz(l96) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l98 = l6;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    l101 = l100;
                    l102 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                    l103 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l104, 4u32, l99)?;
                    ops::i32_store(vm, 0, l104, 8u32, l101)?;
                    ops::i64_store(vm, 0, l104, 16u32, l102)?;
                    ops::i32_store(vm, 0, l104, 24u32, l103)?;
                    l105 = l104;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l105));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 5u32)?;
            l96 = s_i32_0;
        } else {
        }
    }
    'blk_14: {
        if l96 != 0 {
            l106 = l6;
            l107 = l1;
            l108 = l2;
            l109 = l7;
            l110 = l3;
            l111 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t6 = l106;
            let __t7 = l107;
            let __t8 = l108;
            let __t9 = l109;
            let __t10 = l110;
            let __t11 = l111;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 9usize, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
    l112 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 4u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l113 = l6;
            l114 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            l116 = l115;
            l117 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l112, 8u32)?;
            l118 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, l113)?;
            ops::i32_store8(vm, 0, l119, 4u32, l114)?;
            ops::i32_store(vm, 0, l119, 8u32, l116)?;
            ops::i64_store(vm, 0, l119, 16u32, l117)?;
            ops::i32_store(vm, 0, l119, 24u32, l118)?;
            l120 = l119;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l120));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 5u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 10usize, l6, l1, l7, l3, host)?;
            l121 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l122 = l121;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l122));
                } else {
                }
            }
            l123 = l6;
            l124 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l121, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
            l125 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l121, 16u32)?;
            l126 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            l128 = l127;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, l123)?;
            ops::i32_store8(vm, 0, l129, 4u32, l124)?;
            ops::i32_store(vm, 0, l129, 8u32, l125)?;
            ops::i64_store(vm, 0, l129, 16u32, l126)?;
            ops::i32_store(vm, 0, l129, 24u32, l128)?;
            l130 = l129;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l130));
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
    l131 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 4u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l132 = l6;
            l133 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            l135 = l134;
            l136 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l131, 8u32)?;
            l137 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, l132)?;
            ops::i32_store8(vm, 0, l138, 4u32, l133)?;
            ops::i32_store(vm, 0, l138, 8u32, l135)?;
            ops::i64_store(vm, 0, l138, 16u32, l136)?;
            ops::i32_store(vm, 0, l138, 24u32, l137)?;
            l139 = l138;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l139));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 5u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l140 = l6;
            l141 = l1;
            l142 = l2;
            l143 = l7;
            l144 = l3;
            l145 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            vm.deduct_1(host)?;
            let __t12 = l140;
            let __t13 = l141;
            let __t14 = l142;
            let __t15 = l143;
            let __t16 = l144;
            let __t17 = l145;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 12usize, __t12, __t13, __t14, __t15, __t16, __t17);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, s_i32_2, host)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l146, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 4u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l147 = l6;
            l148 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l149 = s_i32_0;
            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
            l150 = l149;
            l151 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
            l152 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l153 = s_i32_0;
            ops::i32_store(vm, 0, l153, 0u32, l147)?;
            ops::i32_store8(vm, 0, l153, 4u32, l148)?;
            ops::i32_store(vm, 0, l153, 8u32, l150)?;
            ops::i64_store(vm, 0, l153, 16u32, l151)?;
            ops::i32_store(vm, 0, l153, 24u32, l152)?;
            l154 = l153;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l154));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 5u32)?;
    'blk_21: {
        if s_i32_0 != 0 {
            l155 = l6;
            vm.deduct_1(host)?;
            l156 = l1;
            l157 = l2;
            l158 = l7;
            l159 = l3;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t18 = l155;
            let __t19 = l156;
            let __t20 = l157;
            let __t21 = l158;
            let __t22 = l159;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_ret_i32(c_map, 13usize, __t18, __t19, __t20, __t21, __t22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l20, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
    'blk_22: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 15usize, l1, l7, s_i32_2, s_i32_3, host)?;
            l160 = s_i64_0;
            l161 = l1;
            l162 = l7;
            l163 = l160;
            'blk_23: {
                if ops::i64_le_u(l162, l163) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l161, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l163, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_24: {
                if s_i32_0 != 0 {
                    l164 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l161, l162, l163, host)?;
                    l165 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store8(vm, 0, l166, 0u32, l164)?;
                    ops::i32_store(vm, 0, l166, 4u32, l165)?;
                    s_i32_0 = l166;
                } else {
                    l167 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                    ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store8(vm, 0, l170, 0u32, l167)?;
                    ops::i32_store(vm, 0, l170, 4u32, l169)?;
                    s_i32_0 = l170;
                }
            }
            l171 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l171, 0u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l171, 4u32)?;
                    l172 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l173 = s_i32_2;
                    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l6, l172, l173, host)?;
                    l174 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l174, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l174, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l175 = l6;
                            l176 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l177 = s_i32_0;
                            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                            l178 = l177;
                            l179 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l174, 8u32)?;
                            l180 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l181 = s_i32_0;
                            ops::i32_store(vm, 0, l181, 0u32, l175)?;
                            ops::i32_store8(vm, 0, l181, 4u32, l176)?;
                            ops::i32_store(vm, 0, l181, 8u32, l178)?;
                            ops::i64_store(vm, 0, l181, 16u32, l179)?;
                            ops::i32_store(vm, 0, l181, 24u32, l180)?;
                            l182 = l181;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l182));
                        } else {
                        }
                    }
                    l183 = l6;
                    l184 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l174, 8u32)?;
                    l185 = s_i32_0;
                    l186 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                    ops::i32_store(vm, 0, l187, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l187, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                    l188 = l187;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l189 = s_i32_0;
                    ops::i32_store(vm, 0, l189, 0u32, l183)?;
                    ops::i32_store8(vm, 0, l189, 4u32, l184)?;
                    ops::i32_store(vm, 0, l189, 8u32, l185)?;
                    ops::i64_store(vm, 0, l189, 16u32, l186)?;
                    ops::i32_store(vm, 0, l189, 24u32, l188)?;
                    l190 = l189;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l190));
                } else {
                }
            }
        } else {
        }
    }
    l191 = l6;
    l192 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l193 = s_i32_0;
    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
    ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
    l194 = l193;
    l195 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l196 = s_i32_0;
    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
    ops::i32_store(vm, 0, l196, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l196, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l196, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l196, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l196, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l196, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l196, 48u32, 7887319652481655620i64)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l196, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l196, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l196, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l196, host)?;
    l197 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l198 = s_i32_0;
    ops::i32_store(vm, 0, l198, 0u32, l191)?;
    ops::i32_store8(vm, 0, l198, 4u32, l192)?;
    ops::i32_store(vm, 0, l198, 8u32, l194)?;
    ops::i64_store(vm, 0, l198, 16u32, l195)?;
    ops::i32_store(vm, 0, l198, 24u32, l197)?;
    l199 = l198;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l199));
    }

    #[inline(never)]
    pub fn f_9cf2fcd80b2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9cf2fcd80b2e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7aaab6f18ee3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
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
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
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
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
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
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    l8 = l0;
    l9 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), l2), host)?;
    l10 = s_i32_0;
    l11 = l2;
    l12 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l13 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l13)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, l11, host)?;
            l11 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l11, l13) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_2;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l11, l16, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l18 = l8;
                    l19 = l9;
                    l20 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 48i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l21, 24u32, 8243124909658808421i64)?;
                    ops::i64_store(vm, 0, l21, 32u32, 8391736016636110196i64)?;
                    ops::i64_store(vm, 0, l21, 40u32, 7142834830620061289i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l22, 16u32, 8462094514329837928i64)?;
                    ops::i32_store8(vm, 0, l22, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l22, 25u32, 100i32)?;
                    ops::i32_store8(vm, 0, l22, 26u32, 32i32)?;
                    ops::i32_store8(vm, 0, l22, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l22, 28u32, 110i32)?;
                    ops::i32_store8(vm, 0, l22, 29u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                    l23 = s_i32_1;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l23, 16u32, 7431059667674167635i64)?;
                    ops::i64_store(vm, 0, l23, 24u32, 7020675452145525106i64)?;
                    ops::i32_store8(vm, 0, l23, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l23, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l23, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l23, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l23, 36u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l23, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l24 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t0 = l18;
                    let __t1 = l19;
                    let __t2 = l20;
                    let __t3 = l24;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            'blk_5: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, l4, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l26 = l8;
                            l27 = l9;
                            l28 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                            l29 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            let __t4 = l26;
                            let __t5 = l27;
                            let __t6 = l28;
                            let __t7 = l29;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l12 = 1i32;
                            l11 = ops::i64_add(l11, 1i64);
                            break 'blk_1;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l17, host)?;
            l30 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l30, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l30, s_i32_1);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l8, l1, l30, l11, l13, l9, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l32 = l31;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l31, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l17, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l10, l17, host)?;
                    l11 = ops::i64_add(l11, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l8, l17, host)?;
            l33 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l34 = l8;
                    l35 = l9;
                    l36 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l37 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t8 = l34;
                    let __t9 = l35;
                    let __t10 = l36;
                    let __t11 = l37;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t8, __t9, __t10, __t11);
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, s_i32_2, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l39 = l8;
                    l40 = l9;
                    l41 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l42 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t12 = l39;
                    let __t13 = l40;
                    let __t14 = l41;
                    let __t15 = l42;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t12, __t13, __t14, __t15);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 5u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_4 = vm.get_mapped_i32(g_map, 5usize)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_7aaab6f18ee3(vm, dispatch, g_map, c_map, l8, l1, ops::i64_add(l11, 1i64), 1i32, s_i32_4, ops::i64_add(l5, 1i64), l9, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l44 = l43;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l43, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, s_i32_2, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l46 = l8;
                    l47 = l9;
                    l48 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l49 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t16 = l46;
                    let __t17 = l47;
                    let __t18 = l48;
                    let __t19 = l49;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 5u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_4 = vm.get_mapped_i32(g_map, 7usize)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_7aaab6f18ee3(vm, dispatch, g_map, c_map, l8, l1, ops::i64_add(l11, 1i64), 1i32, s_i32_4, ops::i64_add(l5, 1i64), l9, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l50 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l51));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l50, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l50, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            'blk_19: {
                if ops::i32_eq(l30, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 18usize, l8, l1, l11, l13, l5, l9, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l53 = l52;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l52, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 12u32)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l52, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, s_i32_2, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l55 = l8;
                    l56 = l9;
                    l57 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                    l58 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t20 = l55;
                    let __t21 = l56;
                    let __t22 = l57;
                    let __t23 = l58;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t20, __t21, __t22, __t23);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 5u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 19usize, l8, l1, l11, l13, l5, l9, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l60 = l59;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l59, 12u32)?;
                    l9 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l59, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, s_i32_2, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l62 = l8;
                    l63 = l9;
                    l64 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                    l65 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    vm.deduct_1(host)?;
                    let __t24 = l62;
                    let __t25 = l63;
                    let __t26 = l64;
                    let __t27 = l65;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t24, __t25, __t26, __t27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 5u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 20usize, l8, l1, l17, l11, l9, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
                    l8 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l67 = l66;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l67));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l66, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l66, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l8, l17, host)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
            vm.deduct_1(host)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l69 = l8;
                    l70 = l9;
                    l71 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                    l72 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t28 = l69;
                    let __t29 = l70;
                    let __t30 = l71;
                    let __t31 = l72;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t28, __t29, __t30, __t31);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 5u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 22usize, l8, l1, l11, l9, 0i32, host)?;
                    l73 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l74 = l8;
                            l75 = l9;
                            l76 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l73, 24u32)?;
                            l77 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            let __t32 = l74;
                            let __t33 = l75;
                            let __t34 = l76;
                            let __t35 = l77;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t32, __t33, __t34, __t35);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, s_i32_0, 0i64, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
                    'blk_30: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                            l79 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l73, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_31: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l79, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l73, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
                            l80 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l73, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l73, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            'blk_32: {
                if ops::i32_eq(l30, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                    'blk_33: {
                        if ops::i32_eq(l30, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l30, s_i32_1);
                        }
                    }
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l1, l11, host)?;
                    l81 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                    'blk_35: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                            l82 = s_i32_0;
                            l83 = l1;
                            l84 = l11;
                            s_i64_0 = ops::i64_load(vm, 0, l82, 8u32)?;
                            l85 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l84, l85) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l85, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l86 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 25usize, l83, l84, l85, host)?;
                                    l87 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store8(vm, 0, l88, 0u32, l86)?;
                                    ops::i32_store(vm, 0, l88, 4u32, l87)?;
                                    s_i32_0 = l88;
                                } else {
                                    l89 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                    l91 = l90;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store8(vm, 0, l92, 0u32, l89)?;
                                    ops::i32_store(vm, 0, l92, 4u32, l91)?;
                                    s_i32_0 = l92;
                                }
                            }
                            l93 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
                                    l94 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, l94, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l82, 8u32)?;
                            l11 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                            'blk_39: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                                    l95 = s_i32_0;
                                    l96 = l8;
                                    l97 = l9;
                                    l98 = l11;
                                    l99 = l95;
                                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                                    let __t36 = l96;
                                    let __t37 = l97;
                                    let __t38 = l98;
                                    let __t39 = l99;
                                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t36, __t37, __t38, __t39);
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l10, l17, host)?;
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_40: {
        if l3 != 0 {
            s_i32_0 = ops::i32_eqz(l12);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_41: {
        if s_i32_0 != 0 {
            l100 = l8;
            l101 = l9;
            l102 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l103, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l103, 24u32, 2320817473364116512i64)?;
            ops::i64_store(vm, 0, l103, 32u32, 3761948674454745711i64)?;
            ops::i64_store(vm, 0, l103, 40u32, 2334395605573640241i64)?;
            ops::i32_store8(vm, 0, l103, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l103, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l103, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l103, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l104 = s_i32_1;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l104, 16u32, 7955925892426787169i64)?;
            ops::i32_store8(vm, 0, l104, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l104, 25u32, 68i32)?;
            ops::i32_store8(vm, 0, l104, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l104, 27u32, 32i32)?;
            ops::i32_store8(vm, 0, l104, 28u32, 100i32)?;
            ops::i32_store8(vm, 0, l104, 29u32, 111i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l103, l104, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
            l105 = s_i32_1;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l105, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l105, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l105, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l105, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l105, 20u32, 110i32)?;
            ops::i32_store8(vm, 0, l105, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l105, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l106 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t40 = l100;
            let __t41 = l101;
            let __t42 = l102;
            let __t43 = l106;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t40, __t41, __t42, __t43);
        } else {
        }
    }
    l107 = l8;
    l108 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l10, host)?;
    l109 = s_i32_0;
    l110 = l9;
    l111 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l114 = s_i32_0;
    ops::i32_store(vm, 0, l114, 0u32, l107)?;
    ops::i32_store8(vm, 0, l114, 4u32, l108)?;
    ops::i32_store(vm, 0, l114, 8u32, l109)?;
    ops::i32_store(vm, 0, l114, 12u32, l110)?;
    ops::i64_store(vm, 0, l114, 16u32, l111)?;
    ops::i32_store(vm, 0, l114, 24u32, l113)?;
    l115 = l114;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l115));
    }

    #[inline(never)]
    pub fn f_7aaab6f18ee3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7aaab6f18ee3_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_628cedb0b9c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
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
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l7 = s_i64_0;
    'blk_1: {
        if l4 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l7, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                            l13 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                            l7 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l14 = 1i64;
                                    l7 = ops::i64_add(l7, 1i64);
                                    'blk_6: {
                                        'blk_7: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            'blk_8: {
                                                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    s_i32_0 = ops::i64_gt_u(l14, 0i64);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_6;
                                            }
                                            l15 = 1114112i64;
                                            l16 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l17 = s_i32_2;
                                            ops::i64_store(vm, 0, l17, 0u32, l15)?;
                                            ops::i64_store(vm, 0, l17, 8u32, l16)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l17, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            l18 = s_i32_0;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                            'blk_9: {
                                                if ops::i32_eq(l18, s_i32_1) != 0 {
                                                    l7 = ops::i64_add(l7, 2i64);
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                                    'blk_10: {
                                                        if ops::i32_eq(l18, s_i32_1) != 0 {
                                                            l14 = ops::i64_add(l14, 1i64);
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                                            'blk_11: {
                                                                if ops::i32_eq(l18, s_i32_1) != 0 {
                                                                    l14 = ops::i64_sub(l14, 1i64);
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                    }
                                                    l7 = ops::i64_add(l7, 1i64);
                                                }
                                            }
                                            continue 'blk_7;
                                            break 'blk_7;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l7, host)?;
                                    l7 = s_i64_0;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
                                    l19 = s_i32_0;
                                    l20 = l0;
                                    l21 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l22 = s_i32_0;
                                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                                    l23 = l22;
                                    l24 = l2;
                                    l25 = l19;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store(vm, 0, l26, 0u32, l20)?;
                                    ops::i32_store8(vm, 0, l26, 4u32, l21)?;
                                    ops::i32_store(vm, 0, l26, 8u32, l23)?;
                                    ops::i64_store(vm, 0, l26, 16u32, l24)?;
                                    ops::i32_store(vm, 0, l26, 24u32, l25)?;
                                    l27 = l26;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l27);
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l11, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    'blk_12: {
                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
                            l7 = s_i64_0;
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l7, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    'blk_13: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l29 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l29, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                    l31 = s_i32_0;
                    l32 = l0;
                    l33 = 1i32;
                    l34 = l31;
                    s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
                    l35 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l32)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l33)?;
                    ops::i32_store(vm, 0, l38, 8u32, l34)?;
                    ops::i64_store(vm, 0, l38, 16u32, l35)?;
                    ops::i32_store(vm, 0, l38, 24u32, l37)?;
                    s_i32_0 = l38;
                } else {
                    l39 = l0;
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 2334111957543710293i64)?;
                    ops::i64_store(vm, 0, l44, 24u32, 7594873770396181609i64)?;
                    ops::i64_store(vm, 0, l44, 32u32, 8243107278864020069i64)?;
                    ops::i32_store8(vm, 0, l44, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l44, 41u32, 110i32)?;
                    ops::i32_store8(vm, 0, l44, 42u32, 99i32)?;
                    ops::i32_store8(vm, 0, l44, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l45 = s_i32_1;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l45, 16u32, 7214875747300567328i64)?;
                    ops::i32_store8(vm, 0, l45, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l45, 25u32, 99i32)?;
                    ops::i32_store8(vm, 0, l45, 26u32, 117i32)?;
                    ops::i32_store8(vm, 0, l45, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l45, 28u32, 101i32)?;
                    ops::i32_store8(vm, 0, l45, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l45, 30u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l44, l45, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l47, 4u32, l40)?;
                    ops::i32_store(vm, 0, l47, 8u32, l42)?;
                    ops::i64_store(vm, 0, l47, 16u32, l43)?;
                    ops::i32_store(vm, 0, l47, 24u32, l46)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = l47;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
            l48 = s_i32_0;
            l49 = l0;
            l50 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            l53 = l2;
            l54 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l49)?;
            ops::i32_store8(vm, 0, l55, 4u32, l50)?;
            ops::i32_store(vm, 0, l55, 8u32, l52)?;
            ops::i64_store(vm, 0, l55, 16u32, l53)?;
            ops::i32_store(vm, 0, l55, 24u32, l54)?;
            s_i32_0 = l55;
        }
    }
    l56 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_f40792fe8b8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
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
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l8 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = l7;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            l16 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 7954891196368708946i64)?;
            ops::i64_store(vm, 0, l17, 24u32, 8295751938406113652i64)?;
            ops::i64_store(vm, 0, l17, 32u32, 7599104626777945189i64)?;
            ops::i64_store(vm, 0, l17, 40u32, 7152877709699540338i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 7152892884083094304i64)?;
            ops::i32_store8(vm, 0, l18, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l18, 25u32, 51i32)?;
            ops::i32_store8(vm, 0, l18, 26u32, 49i32)?;
            ops::i32_store8(vm, 0, l18, 27u32, 49i32)?;
            ops::i32_store8(vm, 0, l18, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 8007502892198620251i64)?;
            ops::i32_store8(vm, 0, l19, 24u32, 112i32)?;
            ops::i32_store8(vm, 0, l19, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l19, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l19, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l19, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l19, 29u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l19, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l12)?;
            ops::i32_store8(vm, 0, l21, 4u32, l13)?;
            ops::i32_store(vm, 0, l21, 8u32, l15)?;
            ops::i64_store(vm, 0, l21, 16u32, l16)?;
            ops::i32_store(vm, 0, l21, 24u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l8, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l24 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l25 = l7;
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    l29 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l30, 16u32, 7308623593077498189i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l30, 24u32, 6734134239452405860i64)?;
                    ops::i64_store(vm, 0, l30, 32u32, 8246202458560162080i64)?;
                    ops::i32_store8(vm, 0, l30, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l30, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l30, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l30, 43u32, 110i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l31, 16u32, 8295751938406113652i64)?;
                    ops::i32_store8(vm, 0, l31, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l31, 25u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l30, l31, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l25)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l26)?;
                    ops::i32_store(vm, 0, l33, 8u32, l28)?;
                    ops::i64_store(vm, 0, l33, 16u32, l29)?;
                    ops::i32_store(vm, 0, l33, 24u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l34);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l35 = s_i32_0;
                    l36 = l7;
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    l40 = l2;
                    l41 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l36)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l37)?;
                    ops::i32_store(vm, 0, l42, 8u32, l39)?;
                    ops::i64_store(vm, 0, l42, 16u32, l40)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l42, 24u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l43);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l44 = s_i64_0;
    l45 = ops::i64_sub(l44, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
    l46 = s_i64_0;
    'blk_5: {
        if ops::i64_lt_u(l46, l45) != 0 {
            l47 = 1114112i64;
            l48 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l49 = s_i32_2;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l46, l49, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l46, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            vm.deduct_1(host)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
                    l51 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l51, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l46 = s_i64_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            l52 = l7;
                            l53 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            l55 = l54;
                            l56 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l57, 16u32, 7308623593077498189i64)?;
                            ops::i64_store(vm, 0, l57, 24u32, 7526754601088589924i64)?;
                            ops::i64_store(vm, 0, l57, 32u32, 8246202458560162080i64)?;
                            ops::i32_store8(vm, 0, l57, 40u32, 101i32)?;
                            ops::i32_store8(vm, 0, l57, 41u32, 115i32)?;
                            ops::i32_store8(vm, 0, l57, 42u32, 101i32)?;
                            ops::i32_store8(vm, 0, l57, 43u32, 110i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l58 = s_i32_1;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l58, 16u32, 8295751938406113652i64)?;
                            ops::i32_store8(vm, 0, l58, 24u32, 101i32)?;
                            ops::i32_store8(vm, 0, l58, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l58, 26u32, 32i32)?;
                            ops::i32_store8(vm, 0, l58, 27u32, 108i32)?;
                            ops::i32_store8(vm, 0, l58, 28u32, 105i32)?;
                            ops::i32_store8(vm, 0, l58, 29u32, 115i32)?;
                            ops::i32_store8(vm, 0, l58, 30u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l57, l58, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            l59 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, l52)?;
                            ops::i32_store8(vm, 0, l60, 4u32, l53)?;
                            ops::i32_store(vm, 0, l60, 8u32, l55)?;
                            ops::i64_store(vm, 0, l60, 16u32, l56)?;
                            ops::i32_store(vm, 0, l60, 24u32, l59)?;
                            l61 = l60;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l61);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                            l62 = s_i32_0;
                            l63 = l7;
                            l64 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            l66 = l65;
                            l67 = l2;
                            l68 = l62;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, l63)?;
                            ops::i32_store8(vm, 0, l69, 4u32, l64)?;
                            ops::i32_store(vm, 0, l69, 8u32, l66)?;
                            ops::i64_store(vm, 0, l69, 16u32, l67)?;
                            ops::i32_store(vm, 0, l69, 24u32, l68)?;
                            l70 = l69;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l70);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
        }
    }
    'blk_9: {
        if ops::i64_ge_u(l46, l45) != 0 {
            l71 = l7;
            l72 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            l75 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l76, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l76, 24u32, 2338615488418245733i64)?;
            ops::i64_store(vm, 0, l76, 32u32, 7575157263497262171i64)?;
            ops::i64_store(vm, 0, l76, 40u32, 8315178114073370734i64)?;
            ops::i32_store8(vm, 0, l76, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l76, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l76, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l76, 51u32, 97i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l77 = s_i32_1;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l77, 16u32, 8387236464176359796i64)?;
            ops::i32_store8(vm, 0, l77, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l77, 25u32, 108i32)?;
            ops::i32_store8(vm, 0, l77, 26u32, 105i32)?;
            ops::i32_store8(vm, 0, l77, 27u32, 115i32)?;
            ops::i32_store8(vm, 0, l77, 28u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l76, l77, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l78 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l71)?;
            ops::i32_store8(vm, 0, l79, 4u32, l72)?;
            ops::i32_store(vm, 0, l79, 8u32, l74)?;
            ops::i64_store(vm, 0, l79, 16u32, l75)?;
            ops::i32_store(vm, 0, l79, 24u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l80);
        } else {
        }
    }
    l81 = 1114112i64;
    vm.deduct_1(host)?;
    l82 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l83 = s_i32_2;
    ops::i64_store(vm, 0, l83, 0u32, l81)?;
    ops::i64_store(vm, 0, l83, 8u32, l82)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l46, l83, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l84 = 1i64;
            l46 = ops::i64_add(l46, 1i64);
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    'blk_13: {
                        if ops::i64_lt_u(l46, l45) != 0 {
                            s_i32_0 = ops::i64_gt_u(l84, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    l85 = 1114112i64;
                    l86 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_2;
                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l46, l87, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l88 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_14: {
                        if ops::i32_eq(l88, s_i32_1) != 0 {
                            l46 = ops::i64_add(l46, 2i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_15: {
                                if ops::i32_eq(l88, s_i32_1) != 0 {
                                    l84 = ops::i64_add(l84, 1i64);
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_16: {
                                        if ops::i32_eq(l88, s_i32_1) != 0 {
                                            l84 = ops::i64_sub(l84, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l46 = ops::i64_add(l46, 1i64);
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
            l46 = ops::i64_add(l46, 1i64);
        }
    }
    l89 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
    l90 = l91;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l46, l45)) != 0 {
                break 'blk_17;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l46, host)?;
            l46 = s_i64_0;
            'blk_19: {
                if ops::i64_ge_u(l46, l45) != 0 {
                    break 'blk_17;
                } else {
                }
            }
            l92 = 1114112i64;
            l93 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_2;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l46, l94, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l46 = ops::i64_add(l46, 1i64);
                    continue 'blk_18;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l7, l1, l46, l4, l5, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l96 = l95;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l96);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
            l46 = s_i64_0;
            'blk_22: {
                if l5 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l97 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                    'blk_23: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                            l98 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l98, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l95, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_24: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l99 = l7;
                                    l100 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                                    l101 = s_i32_0;
                                    l102 = l44;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                    l104 = l103;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, l99)?;
                                    ops::i32_store8(vm, 0, l105, 4u32, l100)?;
                                    ops::i32_store(vm, 0, l105, 8u32, l101)?;
                                    ops::i64_store(vm, 0, l105, 16u32, l102)?;
                                    ops::i32_store(vm, 0, l105, 24u32, l104)?;
                                    l106 = l105;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l106);
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                            l107 = s_i32_0;
                        }
                    }
                } else {
                    l108 = l7;
                    l109 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                    l110 = s_i32_0;
                    l111 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                    l113 = l112;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l114, 4u32, l109)?;
                    ops::i32_store(vm, 0, l114, 8u32, l110)?;
                    ops::i64_store(vm, 0, l114, 16u32, l111)?;
                    ops::i32_store(vm, 0, l114, 24u32, l113)?;
                    l115 = l114;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l115);
                }
            }
            'blk_25: {
                if ops::i32_eqz(l89) != 0 {
                    l89 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                    l90 = s_i32_0;
                } else {
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_26: {
        if ops::i32_eqz(l5) != 0 {
            s_i32_0 = l89;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l116 = l7;
            l117 = 1i32;
            l118 = l90;
            l119 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, l116)?;
            ops::i32_store8(vm, 0, l122, 4u32, l117)?;
            ops::i32_store(vm, 0, l122, 8u32, l118)?;
            ops::i64_store(vm, 0, l122, 16u32, l119)?;
            ops::i32_store(vm, 0, l122, 24u32, l121)?;
            l123 = l122;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l123);
        } else {
        }
    }
    l124 = l7;
    l125 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
    l127 = l126;
    l128 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 60i32, host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 44i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 44i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l129, 16u32, 7521983764430352206i64)?;
    ops::i64_store(vm, 0, l129, 24u32, 8246202458559704681i64)?;
    ops::i64_store(vm, 0, l129, 32u32, 7598805623977112421i64)?;
    ops::i64_store(vm, 0, l129, 40u32, 7236850772546186863i64)?;
    ops::i64_store(vm, 0, l129, 48u32, 3684053639442098464i64)?;
    ops::i32_store8(vm, 0, l129, 56u32, 57i32)?;
    ops::i32_store8(vm, 0, l129, 57u32, 55i32)?;
    ops::i32_store8(vm, 0, l129, 58u32, 32i32)?;
    ops::i32_store8(vm, 0, l129, 59u32, 111i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l130 = s_i32_1;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l130, 16u32, 3546080169821479026i64)?;
    ops::i32_store8(vm, 0, l130, 24u32, 32i32)?;
    ops::i32_store8(vm, 0, l130, 25u32, 108i32)?;
    ops::i32_store8(vm, 0, l130, 26u32, 105i32)?;
    ops::i32_store8(vm, 0, l130, 27u32, 115i32)?;
    ops::i32_store8(vm, 0, l130, 28u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l129, l130, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l131 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, l124)?;
    ops::i32_store8(vm, 0, l132, 4u32, l125)?;
    ops::i32_store(vm, 0, l132, 8u32, l127)?;
    ops::i64_store(vm, 0, l132, 16u32, l128)?;
    ops::i32_store(vm, 0, l132, 24u32, l131)?;
    l133 = l132;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l133);
    }

    #[inline(never)]
    pub fn f_550138d781ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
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
    let mut l41: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = l0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = l9;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l10 = s_i32_0;
            l11 = l7;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            l15 = l5;
            l16 = l2;
            l17 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l11)?;
            ops::i32_store8(vm, 0, l18, 4u32, l12)?;
            ops::i32_store(vm, 0, l18, 8u32, l14)?;
            ops::i32_store(vm, 0, l18, 12u32, l15)?;
            ops::i64_store(vm, 0, l18, 16u32, l16)?;
            ops::i32_store(vm, 0, l18, 24u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l19);
        }
    }
    l20 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l20, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, s_i64_1, host)?;
    l21 = s_i64_0;
    'blk_2: {
        if ops::i64_lt_u(l21, l3) != 0 {
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_3;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l21, l24, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l7, s_i32_1, s_i32_2, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l26 = l7;
                    l27 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    l30 = l5;
                    l31 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l26)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l27)?;
                    ops::i32_store(vm, 0, l33, 8u32, l29)?;
                    ops::i32_store(vm, 0, l33, 12u32, l30)?;
                    ops::i64_store(vm, 0, l33, 16u32, l31)?;
                    ops::i32_store(vm, 0, l33, 24u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 6usize, l7, l1, ops::i64_add(l21, 1i64), l5, 0i32, host)?;
                    l35 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l36 = l7;
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            l39 = l38;
                            l40 = l5;
                            l41 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 24u32)?;
                            l42 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, l36)?;
                            ops::i32_store8(vm, 0, l43, 4u32, l37)?;
                            ops::i32_store(vm, 0, l43, 8u32, l39)?;
                            ops::i32_store(vm, 0, l43, 12u32, l40)?;
                            ops::i64_store(vm, 0, l43, 16u32, l41)?;
                            ops::i32_store(vm, 0, l43, 24u32, l42)?;
                            l44 = l43;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l44);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                    l45 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l45, l5, host)?;
                    vm.deduct_1(host)?;
                    l46 = l4;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                    l47 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l35, 8u32)?;
                    l48 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_1;
                    ops::i64_store(vm, 0, l49, 0u32, l46)?;
                    ops::i32_store(vm, 0, l49, 8u32, l47)?;
                    ops::i32_store(vm, 0, l49, 12u32, l48)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l45, l49, host)?;
                    l50 = l7;
                    l51 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l45, host)?;
                    l54 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l35, 16u32)?;
                    l55 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l58, 4u32, l51)?;
                    ops::i32_store(vm, 0, l58, 8u32, l53)?;
                    ops::i32_store(vm, 0, l58, 12u32, l54)?;
                    ops::i64_store(vm, 0, l58, 16u32, l55)?;
                    ops::i32_store(vm, 0, l58, 24u32, l57)?;
                    l59 = l58;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l59);
                } else {
                }
            }
        } else {
        }
    }
    l60 = l1;
    l61 = l2;
    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
    l62 = s_i64_0;
    'blk_6: {
        if ops::i64_le_u(l61, l62) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l60, 4u32)?;
            s_i32_0 = ops::i64_le_u(l62, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l60, l61, l62, host)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l63)?;
            ops::i32_store(vm, 0, l65, 4u32, l64)?;
            s_i32_0 = l65;
        } else {
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store8(vm, 0, l69, 0u32, l66)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            s_i32_0 = l69;
        }
    }
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
            l71 = s_i32_0;
            s_i32_0 = l71;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            s_i32_0 = l72;
        }
    }
    l73 = s_i32_0;
    l74 = l7;
    l75 = 1i32;
    l76 = l73;
    l77 = l5;
    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
    l78 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l79 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
    l80 = l79;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, l74)?;
    ops::i32_store8(vm, 0, l81, 4u32, l75)?;
    ops::i32_store(vm, 0, l81, 8u32, l76)?;
    ops::i32_store(vm, 0, l81, 12u32, l77)?;
    ops::i64_store(vm, 0, l81, 16u32, l78)?;
    ops::i32_store(vm, 0, l81, 24u32, l80)?;
    l82 = l81;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_e0792ca4bf5c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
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
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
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
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l8 = s_i64_0;
    l9 = 0i32;
    'blk_1: {
        if ops::i64_lt_u(l8, l3) != 0 {
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
            l8 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l8, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l15 = s_i32_0;
            l16 = l7;
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l5;
            l21 = l2;
            l22 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l16)?;
            ops::i32_store8(vm, 0, l23, 4u32, l17)?;
            ops::i32_store(vm, 0, l23, 8u32, l19)?;
            ops::i32_store(vm, 0, l23, 12u32, l20)?;
            ops::i64_store(vm, 0, l23, 16u32, l21)?;
            ops::i32_store(vm, 0, l23, 24u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l24);
        }
    }
    l25 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l25, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l8 = s_i64_0;
    'blk_4: {
        if l9 != 0 {
            'blk_5: {
                if ops::i64_ge_u(l8, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l26 = 1114112i64;
                    l27 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_2;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l28, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l29 = l7;
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    l33 = l5;
                    l34 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l35, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l35, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l36 = s_i32_1;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 7021147503595776358i64)?;
                    ops::i32_store8(vm, 0, l36, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l36, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l36, 26u32, 109i32)?;
                    ops::i32_store8(vm, 0, l36, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l36, 28u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l35, l36, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 17i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 7020021577745986149i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 7451613997850060654i64)?;
                    ops::i32_store8(vm, 0, l37, 32u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l37, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l30)?;
                    ops::i32_store(vm, 0, l39, 8u32, l32)?;
                    ops::i32_store(vm, 0, l39, 12u32, l33)?;
                    ops::i64_store(vm, 0, l39, 16u32, l34)?;
                    ops::i32_store(vm, 0, l39, 24u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l40);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
            l8 = s_i64_0;
        } else {
        }
    }
    l41 = 0i32;
    'blk_7: {
        if ops::i64_lt_u(l8, l3) != 0 {
            l42 = 1114112i64;
            l43 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_2;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l41 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
            l8 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l7, l1, l8, l5, 0i32, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l46 = l7;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = l5;
            l51 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l45, 24u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l46)?;
            ops::i32_store8(vm, 0, l53, 4u32, l47)?;
            ops::i32_store(vm, 0, l53, 8u32, l49)?;
            ops::i32_store(vm, 0, l53, 12u32, l50)?;
            ops::i64_store(vm, 0, l53, 16u32, l51)?;
            ops::i32_store(vm, 0, l53, 24u32, l52)?;
            vm.deduct_1(host)?;
            l54 = l53;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l54);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l45, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l8 = s_i64_0;
    'blk_10: {
        if l41 != 0 {
            'blk_11: {
                if ops::i64_ge_u(l8, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l55 = 1114112i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l57, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l58 = l7;
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    l62 = l5;
                    l63 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l64, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l64, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 8079568156980634995i64)?;
                    ops::i32_store8(vm, 0, l65, 24u32, 97i32)?;
                    ops::i32_store8(vm, 0, l65, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l65, 26u32, 97i32)?;
                    ops::i32_store8(vm, 0, l65, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l65, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l65, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7791348753145947508i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 7598543857531711073i64)?;
                    ops::i32_store8(vm, 0, l66, 32u32, 103i32)?;
                    ops::i32_store8(vm, 0, l66, 33u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l66, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l58)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l59)?;
                    ops::i32_store(vm, 0, l68, 8u32, l61)?;
                    ops::i32_store(vm, 0, l68, 12u32, l62)?;
                    ops::i64_store(vm, 0, l68, 16u32, l63)?;
                    ops::i32_store(vm, 0, l68, 24u32, l67)?;
                    l69 = l68;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l69);
                } else {
                }
            }
            l8 = ops::i64_add(l8, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l70 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l70, l5, host)?;
    l71 = l4;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
    l72 = s_i32_1;
    s_i32_1 = ops::i32_load(vm, 0, l45, 8u32)?;
    l73 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l74 = s_i32_1;
    ops::i64_store(vm, 0, l74, 0u32, l71)?;
    ops::i32_store(vm, 0, l74, 8u32, l72)?;
    ops::i32_store(vm, 0, l74, 12u32, l73)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l70, l74, host)?;
    l75 = l7;
    l76 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l70, host)?;
    l79 = s_i32_0;
    l80 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, l75)?;
    ops::i32_store8(vm, 0, l83, 4u32, l76)?;
    ops::i32_store(vm, 0, l83, 8u32, l78)?;
    ops::i32_store(vm, 0, l83, 12u32, l79)?;
    ops::i64_store(vm, 0, l83, 16u32, l80)?;
    ops::i32_store(vm, 0, l83, 24u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_49913d791989(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l4)?;
    ops::i32_store(vm, 0, l10, 20u32, l5)?;
    ops::i32_store(vm, 0, l10, 24u32, l6)?;
    ops::i32_store(vm, 0, l10, 28u32, l7)?;
    ops::i32_store(vm, 0, l10, 32u32, l8)?;
    ops::i32_store(vm, 0, l10, 36u32, l9)?;
    l11 = l10;
    l12 = l11;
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
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l16, host)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l18 = l17;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l18);
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l19 = l3;
    l20 = 1i32;
    l21 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l19)?;
    ops::i32_store8(vm, 0, l24, 4u32, l20)?;
    ops::i32_store8(vm, 0, l24, 5u32, l21)?;
    ops::i32_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_7662f38394d0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = ops::i64_add(l3, 1i64);
    'blk_1: {
        if ops::i64_ge_u(l7, l4) != 0 {
            l8 = l0;
            l9 = l5;
            l10 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7453010347657421124i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 2334395545444115744i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 7955925875246722932i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 8458727000962712608i64)?;
            ops::i32_store8(vm, 0, l11, 48u32, 109i32)?;
            ops::i32_store8(vm, 0, l11, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l11, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l11, 51u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
            l12 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            let __t0 = l8;
            let __t1 = l9;
            let __t2 = l10;
            let __t3 = l12;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l7, l15, host)?;
    l16 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = ops::i64_add(l3, 2i64);
            'blk_4: {
                if ops::i64_ge_u(l17, l4) != 0 {
                    l18 = l0;
                    l19 = l5;
                    l20 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l21, 24u32, 2320819672387372064i64)?;
                    ops::i64_store(vm, 0, l21, 32u32, 7152877783871678049i64)?;
                    ops::i64_store(vm, 0, l21, 40u32, 7955925646770844192i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 12i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 12i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l22, 16u32, 8458727000962712608i64)?;
                    ops::i32_store8(vm, 0, l22, 24u32, 109i32)?;
                    ops::i32_store8(vm, 0, l22, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l22, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l22, 27u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l23 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    let __t4 = l18;
                    let __t5 = l19;
                    let __t6 = l20;
                    let __t7 = l23;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t4, __t5, __t6, __t7);
                } else {
                }
            }
            l24 = l0;
            l25 = 1i32;
            l26 = 1114112i64;
            l27 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_2;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 16u32, l29)?;
            l31 = l30;
            l32 = l5;
            l33 = ops::i64_add(l17, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l36 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l36, 0u32, l24)?;
            ops::i32_store8(vm, 0, l36, 4u32, l25)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i32_store(vm, 0, l36, 12u32, l32)?;
            ops::i64_store(vm, 0, l36, 16u32, l33)?;
            ops::i32_store(vm, 0, l36, 24u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
        } else {
        }
    }
    l38 = l0;
    l39 = 1i32;
    l40 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 16u32, l40)?;
    l42 = l41;
    l43 = l5;
    l44 = ops::i64_add(l7, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, l38)?;
    ops::i32_store8(vm, 0, l47, 4u32, l39)?;
    ops::i32_store(vm, 0, l47, 8u32, l42)?;
    ops::i32_store(vm, 0, l47, 12u32, l43)?;
    ops::i64_store(vm, 0, l47, 16u32, l44)?;
    ops::i32_store(vm, 0, l47, 24u32, l46)?;
    l48 = l47;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l48));
    }

    #[inline(never)]
    pub fn f_7662f38394d0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7662f38394d0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_70158aefedac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l4;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = l3;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 3689046655486682213i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7214877027816972342i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 2987133834760643439i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l10 = s_i32_1;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l10, 16u32, 8391735975095138080i64)?;
            ops::i32_store8(vm, 0, l10, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l10, 25u32, 109i32)?;
            ops::i32_store8(vm, 0, l10, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l10, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l10, 28u32, 99i32)?;
            ops::i32_store8(vm, 0, l10, 29u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 3611996045403713129i64)?;
            ops::i32_store8(vm, 0, l11, 24u32, 51i32)?;
            ops::i32_store8(vm, 0, l11, 25u32, 53i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l6)?;
            ops::i32_store8(vm, 0, l13, 4u32, l7)?;
            ops::i32_store8(vm, 0, l13, 5u32, l8)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, s_i32_2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l17 = l3;
            l18 = 0i32;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 3761948674454742117i64)?;
            ops::i64_store(vm, 0, l20, 32u32, 2338610071789379634i64)?;
            ops::i64_store(vm, 0, l20, 40u32, 7594873770396181609i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 7309464668146266725i64)?;
            ops::i32_store8(vm, 0, l21, 24u32, 41i32)?;
            ops::i32_store8(vm, 0, l21, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l21, 26u32, 119i32)?;
            ops::i32_store8(vm, 0, l21, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l21, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l21, 29u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l20, l21, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l22 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 7166460028377134447i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 2333783937872980328i64)?;
            ops::i32_store8(vm, 0, l22, 32u32, 53i32)?;
            ops::i32_store8(vm, 0, l22, 33u32, 52i32)?;
            ops::i32_store8(vm, 0, l22, 34u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l22, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l17)?;
            ops::i32_store8(vm, 0, l24, 4u32, l18)?;
            ops::i32_store8(vm, 0, l24, 5u32, l19)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l25);
        } else {
        }
    }
    l26 = l3;
    l27 = 1i32;
    l28 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    l30 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, l26)?;
    ops::i32_store8(vm, 0, l31, 4u32, l27)?;
    ops::i32_store8(vm, 0, l31, 5u32, l28)?;
    ops::i32_store(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_32ff32002f42(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 32i64), host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    l4 = 2228427i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l6, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l7, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l7, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l7, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l7, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    l8 = 2228427i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l10, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 21i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l11, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l11, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_5c8b780c6783(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l55: i64 = 0i64;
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
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    l6 = l3;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l5;
            l8 = 1i32;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l7)?;
            ops::i32_store8(vm, 0, l10, 4u32, l8)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            l12 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l11)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    l15 = 0i32;
    l16 = l2;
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
                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, s_i32_1, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l15 = 1i32;
                    } else {
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if l15 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, l2, s_i32_2, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l22 = l5;
                    l23 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l25, 4u32, l23)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    l27 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l26)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    l29 = l28;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l29);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            'blk_8: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_9: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
                            l31 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l33 = l5;
                                    l34 = 0i32;
                                    l35 = l32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l36 = s_i32_0;
                                    ops::i32_store(vm, 0, l36, 0u32, l33)?;
                                    ops::i32_store8(vm, 0, l36, 4u32, l34)?;
                                    ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                    l37 = l36;
                                    l38 = l6;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, l37)?;
                                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                    l40 = l39;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l40);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                            l6 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l6, l2, s_i32_3, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l42 = l5;
                            l43 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store(vm, 0, l45, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l45, 4u32, l43)?;
                            ops::i32_store(vm, 0, l45, 8u32, l44)?;
                            l46 = l45;
                            l47 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, l46)?;
                            ops::i32_store(vm, 0, l48, 4u32, l47)?;
                            l49 = l48;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l49);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l30 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            'blk_12: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l5, l1, l30, l6, host)?;
                    l50 = s_i32_0;
                    l51 = l50;
                    l52 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l53 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l53, 0u32, l51)?;
                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                    l54 = l53;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l54);
                } else {
                }
            }
        } else {
        }
    }
    l55 = 1114112i64;
    l56 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l57 = s_i32_4;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l58 = s_i32_6;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 9usize, l5, l1, 0i64, 0i32, l57, 0i64, l58, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l60 = l5;
            l61 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l59, 24u32)?;
            l62 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l60)?;
            ops::i32_store8(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            l65 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, l64)?;
            ops::i32_store(vm, 0, l66, 4u32, l65)?;
            l67 = l66;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l67);
        } else {
        }
    }
    l68 = l5;
    l69 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, l68)?;
    ops::i32_store8(vm, 0, l71, 4u32, l69)?;
    ops::i32_store(vm, 0, l71, 8u32, l70)?;
    l72 = l71;
    l73 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, l72)?;
    ops::i32_store(vm, 0, l74, 4u32, l73)?;
    l75 = l74;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_e5967ecdb176(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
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
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
    l6 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = l5;
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 58i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 8171062582550548591i64)?;
            ops::i64_store(vm, 0, l14, 32u32, 2333181761949952373i64)?;
            ops::i64_store(vm, 0, l14, 40u32, 7308251910953001334i64)?;
            ops::i64_store(vm, 0, l14, 48u32, 8096100383734719585i64)?;
            ops::i32_store8(vm, 0, l14, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l14, 57u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 8100131176265901151i64)?;
            ops::i32_store8(vm, 0, l15, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 25u32, 105i32)?;
            ops::i32_store8(vm, 0, l15, 26u32, 111i32)?;
            ops::i32_store8(vm, 0, l15, 27u32, 110i32)?;
            ops::i32_store8(vm, 0, l15, 28u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l7)?;
            ops::i32_store8(vm, 0, l17, 4u32, l8)?;
            ops::i32_store(vm, 0, l17, 8u32, l12)?;
            ops::i64_store(vm, 0, l17, 16u32, l13)?;
            ops::i32_store(vm, 0, l17, 24u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = 1114112i64;
    l20 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_2;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l1, l6, l21, host)?;
    l22 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l22, s_i32_2, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = l5;
            l25 = 0i32;
            l26 = 0i64;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            l30 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l24)?;
            ops::i32_store8(vm, 0, l32, 4u32, l25)?;
            ops::i32_store(vm, 0, l32, 8u32, l29)?;
            ops::i64_store(vm, 0, l32, 16u32, l30)?;
            ops::i32_store(vm, 0, l32, 24u32, l31)?;
            l33 = l32;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l34 = l5;
            l35 = 0i32;
            l36 = 0i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            l40 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 57i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 41i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 2319692690148770848i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 8390876208520262753i64)?;
            ops::i64_store(vm, 0, l41, 40u32, 7956013753414610720i64)?;
            ops::i64_store(vm, 0, l41, 48u32, 8100131176265901151i64)?;
            ops::i32_store8(vm, 0, l41, 56u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l42, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l42, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l42, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l42, 19u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l41, l42, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l34)?;
            ops::i32_store8(vm, 0, l44, 4u32, l35)?;
            ops::i32_store(vm, 0, l44, 8u32, l39)?;
            ops::i64_store(vm, 0, l44, 16u32, l40)?;
            ops::i32_store(vm, 0, l44, 24u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l45);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
    l46 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l47 = l5;
            l48 = 0i32;
            l49 = 0i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            l53 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 56i32, host)?;
            l54 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l54, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l54, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l54, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l54, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l54, 48u32, 8387498147775930738i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l55 = s_i32_1;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l55, 16u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l55, 24u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l54, l55, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l47)?;
            ops::i32_store8(vm, 0, l57, 4u32, l48)?;
            ops::i32_store(vm, 0, l57, 8u32, l52)?;
            ops::i64_store(vm, 0, l57, 16u32, l53)?;
            ops::i32_store(vm, 0, l57, 24u32, l56)?;
            l58 = l57;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l58);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), l46), 1i64), host)?;
    l59 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l59, s_i32_1, host)?;
    l60 = l1;
    l61 = l46;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l62 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        if ops::i64_le_u(l61, l62) != 0 {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l60, 4u32)?;
            s_i32_0 = ops::i64_le_u(l62, ops::i64_extend_i32_u(s_i32_1));
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l60, l61, l62, host)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l63)?;
            ops::i32_store(vm, 0, l65, 4u32, l64)?;
            s_i32_0 = l65;
        } else {
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store8(vm, 0, l69, 0u32, l66)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            s_i32_0 = l69;
        }
    }
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
            l71 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l59, l71, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l59, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
    l72 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
    'blk_8: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
            l73 = s_i32_0;
            l74 = l5;
            l75 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
            l76 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l73, 8u32)?;
            l77 = ops::i64_add(l46, ops::i64_sub(s_i64_1, 1i64));
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, l74)?;
            ops::i32_store8(vm, 0, l80, 4u32, l75)?;
            ops::i32_store(vm, 0, l80, 8u32, l76)?;
            ops::i64_store(vm, 0, l80, 16u32, l77)?;
            ops::i32_store(vm, 0, l80, 24u32, l79)?;
            l81 = l80;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l81);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                    l82 = s_i32_0;
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 13usize, l5, l1, l46, l3, 0i32, host)?;
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l84 = l5;
            l85 = 0i32;
            l86 = 0i64;
            l87 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i64_store(vm, 0, l88, 0u32, l86)?;
            ops::i64_store(vm, 0, l88, 8u32, l87)?;
            l89 = l88;
            l90 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l83, 24u32)?;
            l91 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, l84)?;
            ops::i32_store8(vm, 0, l92, 4u32, l85)?;
            ops::i32_store(vm, 0, l92, 8u32, l89)?;
            ops::i64_store(vm, 0, l92, 16u32, l90)?;
            ops::i32_store(vm, 0, l92, 24u32, l91)?;
            l93 = l92;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l93);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l94 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l94, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l83, 8u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l94, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l94, host)?;
    l95 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l95, 0i64, host)?;
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
    'blk_11: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
            l97 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
            'blk_12: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l98 = l5;
                    l99 = 0i32;
                    l100 = 0i64;
                    l101 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i64_store(vm, 0, l102, 0u32, l100)?;
                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    l104 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l105, 16u32, 7310575252086552133i64)?;
                    ops::i64_store(vm, 0, l105, 24u32, 3545518319379685476i64)?;
                    ops::i64_store(vm, 0, l105, 32u32, 8315162648046563360i64)?;
                    ops::i64_store(vm, 0, l105, 40u32, 7957695015410037347i64)?;
                    ops::i32_store8(vm, 0, l105, 48u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l106 = s_i32_1;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l106, 16u32, 2334379873393669485i64)?;
                    ops::i64_store(vm, 0, l106, 24u32, 7306087014282391151i64)?;
                    ops::i32_store8(vm, 0, l106, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l106, 33u32, 73i32)?;
                    ops::i32_store8(vm, 0, l106, 34u32, 68i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l105, l106, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l107 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l108, 4u32, l99)?;
                    ops::i32_store(vm, 0, l108, 8u32, l103)?;
                    ops::i64_store(vm, 0, l108, 16u32, l104)?;
                    ops::i32_store(vm, 0, l108, 24u32, l107)?;
                    l109 = l108;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l109);
                } else {
                }
            }
            l110 = l5;
            l111 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
            l112 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l83, 16u32)?;
            l113 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, l110)?;
            ops::i32_store8(vm, 0, l116, 4u32, l111)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l116, 8u32, l112)?;
            ops::i64_store(vm, 0, l116, 16u32, l113)?;
            ops::i32_store(vm, 0, l116, 24u32, l115)?;
            s_i32_0 = l116;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l117 = l5;
                    l118 = 0i32;
                    l119 = 0i64;
                    l120 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l121 = s_i32_0;
                    ops::i64_store(vm, 0, l121, 0u32, l119)?;
                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                    l122 = l121;
                    l123 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 56i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                    ops::i32_store(vm, 0, l124, 4u32, 40i32)?;
                    ops::i32_store(vm, 0, l124, 8u32, 40i32)?;
                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l124, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l124, 24u32, 7310575252086552165i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l124, 32u32, 3545518319379685476i64)?;
                    ops::i64_store(vm, 0, l124, 40u32, 8315162648046563360i64)?;
                    ops::i64_store(vm, 0, l124, 48u32, 7957695015410037347i64)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l124, host)?;
                    l125 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, l117)?;
                    ops::i32_store8(vm, 0, l126, 4u32, l118)?;
                    ops::i32_store(vm, 0, l126, 8u32, l122)?;
                    ops::i64_store(vm, 0, l126, 16u32, l123)?;
                    ops::i32_store(vm, 0, l126, 24u32, l125)?;
                    s_i32_0 = l126;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                    l127 = s_i32_0;
                    l128 = l5;
                    l129 = 0i32;
                    l130 = 0i64;
                    l131 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l132 = s_i32_0;
                    ops::i64_store(vm, 0, l132, 0u32, l130)?;
                    ops::i64_store(vm, 0, l132, 8u32, l131)?;
                    l133 = l132;
                    l134 = l2;
                    l135 = l127;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, l128)?;
                    ops::i32_store8(vm, 0, l136, 4u32, l129)?;
                    ops::i32_store(vm, 0, l136, 8u32, l133)?;
                    ops::i64_store(vm, 0, l136, 16u32, l134)?;
                    ops::i32_store(vm, 0, l136, 24u32, l135)?;
                    s_i32_0 = l136;
                }
            }
        }
    }
    vm.deduct_1(host)?;
    l137 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l137);
    }

    #[inline(never)]
    pub fn f_c5ec6cc14731(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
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
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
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
    let mut l85: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_2;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l3, l9, host)?;
    l10 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, ops::i64_add(l3, 1i64), host)?;
    l11 = s_i64_0;
    l12 = 0i32;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l13 = 1114112i64;
            l14 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_3;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l11, l15, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l6, s_i32_1, s_i32_2, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l17 = l6;
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    l21 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l17)?;
                    ops::i32_store8(vm, 0, l23, 4u32, l18)?;
                    ops::i32_store(vm, 0, l23, 8u32, l20)?;
                    ops::i64_store(vm, 0, l23, 16u32, l21)?;
                    ops::i32_store(vm, 0, l23, 24u32, l22)?;
                    l24 = l23;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l24);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 5u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, ops::i64_add(l11, 1i64), host)?;
                    l11 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l6, l1, l11, l4, 1i32, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l26);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l25, 16u32)?;
    l27 = s_i64_0;
    'blk_5: {
        if l12 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, l27, host)?;
            l27 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l27, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l28 = l6;
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    l32 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l33, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l33, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l33, 40u32, 7311152469229203049i64)?;
                    ops::i32_store8(vm, 0, l33, 48u32, 114i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 103i32)?;
                    ops::i32_store8(vm, 0, l34, 25u32, 84i32)?;
                    ops::i32_store8(vm, 0, l34, 26u32, 111i32)?;
                    ops::i32_store8(vm, 0, l34, 27u32, 87i32)?;
                    ops::i32_store8(vm, 0, l34, 28u32, 97i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l34, 29u32, 115i32)?;
                    ops::i32_store8(vm, 0, l34, 30u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l29)?;
                    ops::i32_store(vm, 0, l36, 8u32, l31)?;
                    ops::i64_store(vm, 0, l36, 16u32, l32)?;
                    ops::i32_store(vm, 0, l36, 24u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l37);
                } else {
                }
            }
            l38 = 1114112i64;
            l39 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_3;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l27, l40, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l6, s_i32_1, s_i32_2, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = l6;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    l46 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l43)?;
                    ops::i32_store(vm, 0, l48, 8u32, l45)?;
                    ops::i64_store(vm, 0, l48, 16u32, l46)?;
                    ops::i32_store(vm, 0, l48, 24u32, l47)?;
                    l49 = l48;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l49);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 5u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l50 = l6;
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l52 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    l54 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l55, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l55, 24u32, 2321945572294214688i64)?;
                    ops::i64_store(vm, 0, l55, 32u32, 2334956331002195043i64)?;
                    ops::i64_store(vm, 0, l55, 40u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l55, 48u32, 114i32)?;
                    ops::i32_store8(vm, 0, l55, 49u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l56, 16u32, 7311152469229203049i64)?;
                    ops::i64_store(vm, 0, l56, 24u32, 7598263422823986290i64)?;
                    ops::i64_store(vm, 0, l56, 32u32, 7886754400613721966i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l55, l56, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l58, 4u32, l51)?;
                    ops::i32_store(vm, 0, l58, 8u32, l53)?;
                    ops::i64_store(vm, 0, l58, 16u32, l54)?;
                    ops::i32_store(vm, 0, l58, 24u32, l57)?;
                    l59 = l58;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l59);
                } else {
                }
            }
            l27 = ops::i64_add(l27, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l60 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l60, l10, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l25, 8u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l60, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l60, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 12u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, l6, l61, host)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 8u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l64 = l6;
                            l65 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            l67 = l66;
                            l68 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, l64)?;
                            ops::i32_store8(vm, 0, l70, 4u32, l65)?;
                            ops::i32_store(vm, 0, l70, 8u32, l67)?;
                            ops::i64_store(vm, 0, l70, 16u32, l68)?;
                            ops::i32_store(vm, 0, l70, 24u32, l69)?;
                            l71 = l70;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(l71);
                        } else {
                        }
                    }
                    l72 = l6;
                    l73 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                    l74 = s_i32_0;
                    l75 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l72)?;
                    ops::i32_store8(vm, 0, l78, 4u32, l73)?;
                    ops::i32_store(vm, 0, l78, 8u32, l74)?;
                    ops::i64_store(vm, 0, l78, 16u32, l75)?;
                    ops::i32_store(vm, 0, l78, 24u32, l77)?;
                    l79 = l78;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l79);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l6, l61, host)?;
    l80 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l80, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l81 = l6;
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            l85 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l80, 8u32)?;
            l86 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l81)?;
            ops::i32_store8(vm, 0, l87, 4u32, l82)?;
            ops::i32_store(vm, 0, l87, 8u32, l84)?;
            ops::i64_store(vm, 0, l87, 16u32, l85)?;
            ops::i32_store(vm, 0, l87, 24u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l88);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l80, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l6, s_i32_1, host)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l90 = l6;
            l91 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            l94 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l89, 8u32)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, l90)?;
            ops::i32_store8(vm, 0, l96, 4u32, l91)?;
            ops::i32_store(vm, 0, l96, 8u32, l93)?;
            ops::i64_store(vm, 0, l96, 16u32, l94)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l96, 24u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l97);
        } else {
        }
    }
    l98 = l6;
    l99 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l89, 8u32)?;
    l100 = s_i32_0;
    l101 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
    l103 = l102;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l104 = s_i32_0;
    ops::i32_store(vm, 0, l104, 0u32, l98)?;
    ops::i32_store8(vm, 0, l104, 4u32, l99)?;
    ops::i32_store(vm, 0, l104, 8u32, l100)?;
    ops::i64_store(vm, 0, l104, 16u32, l101)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l104, 24u32, l103)?;
    l105 = l104;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l105);
    }

    #[inline(never)]
    pub fn f_dc9fe24fc521(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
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
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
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
    let mut l138: i32 = 0i32;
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
    l6 = s_i32_0;
    l7 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 1usize, l7, l1, ops::i64_add(l3, 1i64), l4, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l7;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l9)?;
            ops::i32_store8(vm, 0, l15, 4u32, l10)?;
            ops::i32_store(vm, 0, l15, 8u32, l12)?;
            ops::i64_store(vm, 0, l15, 16u32, l13)?;
            ops::i32_store(vm, 0, l15, 24u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l8, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, s_i32_1, host)?;
    l17 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l17, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l7;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            l22 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l18)?;
            ops::i32_store8(vm, 0, l24, 4u32, l19)?;
            ops::i32_store(vm, 0, l24, 8u32, l21)?;
            ops::i64_store(vm, 0, l24, 16u32, l22)?;
            ops::i32_store(vm, 0, l24, 24u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l26 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l8, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l1, s_i64_1, host)?;
    l27 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l27, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l28 = l7;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 2338328219547684975i64)?;
            ops::i64_store(vm, 0, l33, 32u32, 2334956331002456429i64)?;
            ops::i64_store(vm, 0, l33, 40u32, 7454127484640130153i64)?;
            ops::i32_store8(vm, 0, l33, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 49u32, 116i32)?;
            ops::i32_store8(vm, 0, l33, 50u32, 32i32)?;
            ops::i32_store8(vm, 0, l33, 51u32, 40i32)?;
            ops::i32_store8(vm, 0, l33, 52u32, 91i32)?;
            ops::i32_store8(vm, 0, l33, 53u32, 118i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 2340781491832056929i64)?;
            ops::i64_store(vm, 0, l34, 24u32, 7161954231051903323i64)?;
            ops::i64_store(vm, 0, l34, 32u32, 7021786302599145821i64)?;
            ops::i32_store8(vm, 0, l34, 40u32, 110i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l34, 41u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l28)?;
            ops::i32_store8(vm, 0, l36, 4u32, l29)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i64_store(vm, 0, l36, 16u32, l32)?;
            ops::i32_store(vm, 0, l36, 24u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l26, l1, l27, l4, l5, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = l38;
            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l41 = s_i32_0;
            vm.memory_copy(0, 0, l41, l39, 28i32, host)?;
            ops::i32_store(vm, 0, l41, 0u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 24u32)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l44, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l44, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l44, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l44, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l44, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l44, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l44, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l44, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l44, host)?;
    l45 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l43, l45, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l46 = s_i32_0;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = l2;
            l51 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l46)?;
            ops::i32_store8(vm, 0, l52, 4u32, l47)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l52, 8u32, l49)?;
            ops::i64_store(vm, 0, l52, 16u32, l50)?;
            ops::i32_store(vm, 0, l52, 24u32, l51)?;
            l53 = l52;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l53);
        } else {
        }
    }
    l54 = 1114112i64;
    l55 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l56 = s_i32_2;
    ops::i64_store(vm, 0, l56, 0u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l1, l27, l56, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l57, host)?;
    l58 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l58, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l58, s_i32_1);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_4 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 12usize, l26, l1, l58, l27, ops::i64_extend_i32_u(s_i32_4), l4, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
                    l60 = s_i32_0;
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    l64 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 24u32)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, l60)?;
                    ops::i32_store8(vm, 0, l66, 4u32, l61)?;
                    ops::i32_store(vm, 0, l66, 8u32, l63)?;
                    ops::i64_store(vm, 0, l66, 16u32, l64)?;
                    ops::i32_store(vm, 0, l66, 24u32, l65)?;
                    l67 = l66;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l67);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
            l68 = s_i32_0;
            l69 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
            l70 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l59, 16u32)?;
            l71 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l68)?;
            ops::i32_store8(vm, 0, l74, 4u32, l69)?;
            ops::i32_store(vm, 0, l74, 8u32, l70)?;
            ops::i64_store(vm, 0, l74, 16u32, l71)?;
            ops::i32_store(vm, 0, l74, 24u32, l73)?;
            l75 = l74;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l75);
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l76 = s_i32_2;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_3;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l26, l57, l76, l77, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l80 = s_i32_0;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            l84 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l83)?;
            ops::i64_store(vm, 0, l86, 16u32, l84)?;
            ops::i32_store(vm, 0, l86, 24u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l88 = l1;
            l89 = l27;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l90 = ops::i64_extend_i32_u(s_i32_0);
            'blk_11: {
                if ops::i64_le_u(l89, l90) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l88, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l90, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l91 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l88, l89, l90, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l91)?;
                    ops::i32_store(vm, 0, l93, 4u32, l92)?;
                    s_i32_0 = l93;
                } else {
                    l94 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    l96 = l95;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store8(vm, 0, l97, 0u32, l94)?;
                    ops::i32_store(vm, 0, l97, 4u32, l96)?;
                    s_i32_0 = l97;
                }
            }
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                    l99 = s_i32_0;
                    s_i32_0 = l99;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    s_i32_0 = l100;
                }
            }
            l101 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l26, s_i32_1, l101, host)?;
            l102 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 4u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
                    l103 = s_i32_0;
                    l104 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    l107 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
                    l108 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l109 = s_i32_0;
                    ops::i32_store(vm, 0, l109, 0u32, l103)?;
                    ops::i32_store8(vm, 0, l109, 4u32, l104)?;
                    ops::i32_store(vm, 0, l109, 8u32, l106)?;
                    ops::i64_store(vm, 0, l109, 16u32, l107)?;
                    ops::i32_store(vm, 0, l109, 24u32, l108)?;
                    l110 = l109;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l110);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l111 = s_i32_0;
            l112 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l114 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            l116 = l115;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, l111)?;
            ops::i32_store8(vm, 0, l117, 4u32, l112)?;
            ops::i32_store(vm, 0, l117, 8u32, l113)?;
            ops::i64_store(vm, 0, l117, 16u32, l114)?;
            ops::i32_store(vm, 0, l117, 24u32, l116)?;
            l118 = l117;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l118);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_eq(l58, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l58, s_i32_1);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l119 = s_i32_0;
            l120 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            l123 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l124, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l124, 24u32, 8241996475704889455i64)?;
            ops::i64_store(vm, 0, l124, 32u32, 8243118315559740775i64)?;
            ops::i64_store(vm, 0, l124, 40u32, 2334106385645858401i64)?;
            ops::i32_store8(vm, 0, l124, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l124, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l124, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l124, 51u32, 32i32)?;
            ops::i32_store8(vm, 0, l124, 52u32, 109i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l125 = s_i32_1;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l125, 16u32, 7022900863679296609i64)?;
            ops::i64_store(vm, 0, l125, 24u32, 2338053341355275628i64)?;
            ops::i64_store(vm, 0, l125, 32u32, 7161954231051903323i64)?;
            ops::i32_store8(vm, 0, l125, 40u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l124, l125, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l126 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, l119)?;
            ops::i32_store8(vm, 0, l127, 4u32, l120)?;
            ops::i32_store(vm, 0, l127, 8u32, l122)?;
            ops::i64_store(vm, 0, l127, 16u32, l123)?;
            ops::i32_store(vm, 0, l127, 24u32, l126)?;
            l128 = l127;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l128);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
    l129 = s_i32_0;
    l130 = 1i32;
    l131 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l132 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l132, 16u32, l131)?;
    l133 = l132;
    l134 = ops::i64_add(l27, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    l136 = l135;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, l129)?;
    ops::i32_store8(vm, 0, l137, 4u32, l130)?;
    ops::i32_store(vm, 0, l137, 8u32, l133)?;
    ops::i64_store(vm, 0, l137, 16u32, l134)?;
    ops::i32_store(vm, 0, l137, 24u32, l136)?;
    l138 = l137;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l138);
    }

}
