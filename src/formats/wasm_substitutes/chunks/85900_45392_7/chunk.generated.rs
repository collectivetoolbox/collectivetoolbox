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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_7`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_fd75de8cc408(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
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
    let mut l52: i64 = 0i64;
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
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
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
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 60i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 44i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 44i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 7022836323424560416i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7306000179941960050i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 8028075772644256867i64)?;
            ops::i64_store(vm, 0, l9, 48u32, 7236850772546169966i64)?;
            ops::i32_store8(vm, 0, l9, 56u32, 32i32)?;
            ops::i32_store8(vm, 0, l9, 57u32, 69i32)?;
            ops::i32_store8(vm, 0, l9, 58u32, 79i32)?;
            ops::i32_store8(vm, 0, l9, 59u32, 70i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l5)?;
            ops::i32_store(vm, 0, l11, 4u32, l7)?;
            ops::i64_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 16u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 7022836323424560416i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 8386019665580747122i64)?;
            ops::i32_store8(vm, 0, l19, 40u32, 32i32)?;
            l20 = l19;
            s_i64_1 = ops::i64_load(vm, 0, l13, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l13, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l21 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l22, 16u32, l20)?;
            ops::i32_store(vm, 0, l22, 20u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l14)?;
            ops::i32_store(vm, 0, l24, 4u32, l16)?;
            ops::i64_store(vm, 0, l24, 8u32, l17)?;
            ops::i32_store(vm, 0, l24, 16u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l26 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l27 = s_i32_1;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l27, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l26, l27, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l29 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l13, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l13, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l30 = s_i32_3;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 8241998674712161893i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 105i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 97i32)?;
            ops::i32_store8(vm, 0, l30, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l30, 27u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l29, s_i64_1, s_i64_2, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
            'blk_4: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    l35 = l1;
                    l36 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l32)?;
                    ops::i32_store(vm, 0, l37, 4u32, l34)?;
                    ops::i64_store(vm, 0, l37, 8u32, l35)?;
                    ops::i32_store(vm, 0, l37, 16u32, l36)?;
                    l38 = l37;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l38);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), 8i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
            l39 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l39, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l39, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l39, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l29, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l39, s_i32_1, host)?;
            l40 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l39, host)?;
            l41 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l1, 1i64, host)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l40)?;
            ops::i32_store(vm, 0, l45, 4u32, l41)?;
            ops::i64_store(vm, 0, l45, 8u32, l42)?;
            ops::i32_store(vm, 0, l45, 16u32, l44)?;
            l46 = l45;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l26, 47i32, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l26, 1i32, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            l52 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l54, 16u32, 8461811939942166101i64)?;
            ops::i64_store(vm, 0, l54, 24u32, 7953754356895326317i64)?;
            ops::i32_store8(vm, 0, l54, 32u32, 116i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l54, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l54, 34u32, 39i32)?;
            l55 = l54;
            l56 = l26;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l57 = s_i32_1;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l57, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l57, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l57, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l57, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l57, 20u32, 32i32)?;
            l58 = l57;
            s_i64_1 = ops::i64_load(vm, 0, l13, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l13, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l59 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
            l60 = s_i32_1;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l60, 16u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l60, 24u32, 7233173991607836787i64)?;
            ops::i64_store(vm, 0, l60, 32u32, 2316884473027194473i64)?;
            ops::i64_store(vm, 0, l60, 40u32, 2819364917393651496i64)?;
            ops::i32_store8(vm, 0, l60, 48u32, 58i32)?;
            l61 = l60;
            l62 = l26;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l63 = s_i32_1;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l63, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l63, 17u32, 41i32)?;
            l64 = l63;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l65 = s_i32_1;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l65, 16u32, l55)?;
            ops::i32_store(vm, 0, l65, 20u32, l56)?;
            ops::i32_store(vm, 0, l65, 24u32, l58)?;
            ops::i32_store(vm, 0, l65, 28u32, l59)?;
            ops::i32_store(vm, 0, l65, 32u32, l61)?;
            ops::i32_store(vm, 0, l65, 36u32, l62)?;
            ops::i32_store(vm, 0, l65, 40u32, l64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l53, l65, host)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l49)?;
            ops::i32_store(vm, 0, l67, 4u32, l51)?;
            ops::i64_store(vm, 0, l67, 8u32, l52)?;
            ops::i32_store(vm, 0, l67, 16u32, l66)?;
            l68 = l67;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l68);
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l69 = s_i32_3;
    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
    ops::i32_store(vm, 0, l69, 4u32, 20i32)?;
    ops::i32_store(vm, 0, l69, 8u32, 20i32)?;
    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l69, 16u32, 8746395235907890789i64)?;
    ops::i64_store(vm, 0, l69, 24u32, 8241998674559856492i64)?;
    ops::i32_store8(vm, 0, l69, 32u32, 105i32)?;
    ops::i32_store8(vm, 0, l69, 33u32, 97i32)?;
    ops::i32_store8(vm, 0, l69, 34u32, 110i32)?;
    ops::i32_store8(vm, 0, l69, 35u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 16usize, l0, l1, l3, l69, host)?;
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i64_0 = ops::i64_load(vm, 0, l70, 32u32)?;
            l74 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l70, 40u32)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l71)?;
            ops::i32_store(vm, 0, l76, 4u32, l73)?;
            ops::i64_store(vm, 0, l76, 8u32, l74)?;
            ops::i32_store(vm, 0, l76, 16u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l70, 8u32)?;
    l78 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l70, 16u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l70, 24u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l79 = s_i32_3;
    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
    ops::i32_store(vm, 0, l79, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l79, 8u32, 12i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l79, 16u32, 8241998674712161893i64)?;
    ops::i32_store8(vm, 0, l79, 24u32, 105i32)?;
    ops::i32_store8(vm, 0, l79, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l79, 26u32, 110i32)?;
    ops::i32_store8(vm, 0, l79, 27u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l78, s_i64_1, s_i64_2, l79, host)?;
    l80 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
    'blk_8: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            s_i64_0 = ops::i64_load(vm, 0, l70, 32u32)?;
            l84 = s_i64_0;
            l85 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l81)?;
            ops::i32_store(vm, 0, l86, 4u32, l83)?;
            ops::i64_store(vm, 0, l86, 8u32, l84)?;
            ops::i32_store(vm, 0, l86, 16u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l70, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_1), 8i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
    l88 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l88, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l88, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l70, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l88, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l78, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l88, s_i32_1, host)?;
    l89 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l88, host)?;
    l90 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l70, 32u32)?;
    l91 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l94 = s_i32_0;
    ops::i32_store8(vm, 0, l94, 0u32, l89)?;
    ops::i32_store(vm, 0, l94, 4u32, l90)?;
    ops::i64_store(vm, 0, l94, 8u32, l91)?;
    ops::i32_store(vm, 0, l94, 16u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_468583323187(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
    let mut l7: i32 = 0i32;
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
    let mut l42: i64 = 0i64;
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
    let mut l68: i32 = 0i32;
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
    let mut l91: i64 = 0i64;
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
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, 0i64, 0i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
            l12 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l9)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i64_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 16u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l15);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l16 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_lt_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l16, 1i64, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_2;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l18 = s_i32_3;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 7288830197622924897i64)?;
            ops::i32_store8(vm, 0, l18, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l18, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l18, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l18, 27u32, 32i32)?;
            l19 = l18;
            l20 = l2;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l21 = s_i32_3;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l21, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l21, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l21, 18u32, 125i32)?;
            ops::i32_store8(vm, 0, l21, 19u32, 39i32)?;
            l22 = l21;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l23 = s_i32_3;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 16u32, l19)?;
            ops::i32_store(vm, 0, l23, 20u32, l20)?;
            ops::i32_store(vm, 0, l23, 24u32, l22)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l23, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, s_i32_2, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l25 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l24, 24u32)?;
                    l28 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 32u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l25)?;
                    ops::i32_store(vm, 0, l30, 4u32, l27)?;
                    ops::i64_store(vm, 0, l30, 8u32, l28)?;
                    ops::i32_store(vm, 0, l30, 16u32, l29)?;
                    l31 = l30;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l31);
                } else {
                }
            }
            l32 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i64_0 = ops::i64_load(vm, 0, l24, 24u32)?;
            l35 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l32)?;
            ops::i32_store(vm, 0, l38, 4u32, l34)?;
            ops::i64_store(vm, 0, l38, 8u32, l35)?;
            ops::i32_store(vm, 0, l38, 16u32, l37)?;
            l39 = l38;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l39);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l40 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 16i64, host)?;
    l41 = s_i32_0;
    l42 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l16, 0i64, 0i32, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    s_i64_0 = ops::i64_load(vm, 0, l43, 16u32)?;
                    l47 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 24u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l44)?;
                    ops::i32_store(vm, 0, l49, 4u32, l46)?;
                    ops::i64_store(vm, 0, l49, 8u32, l47)?;
                    ops::i32_store(vm, 0, l49, 16u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l50);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_8: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l40, s_i32_1, host)?;
                    l40 = s_i32_0;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l43, 16u32)?;
            l16 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_9: {
                if ops::i64_ge_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    l54 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l56, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l56, 24u32, 8028901225442191136i64)?;
                    ops::i64_store(vm, 0, l56, 32u32, 7813297991429548403i64)?;
                    ops::i64_store(vm, 0, l56, 40u32, 8461811968597388905i64)?;
                    ops::i32_store8(vm, 0, l56, 48u32, 109i32)?;
                    ops::i32_store8(vm, 0, l56, 49u32, 32i32)?;
                    l57 = l56;
                    l58 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l59 = s_i32_1;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l59, 16u32, 8390876208520243002i64)?;
                    ops::i32_store8(vm, 0, l59, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l59, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l59, 26u32, 103i32)?;
                    ops::i32_store8(vm, 0, l59, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l59, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l59, 29u32, 116i32)?;
                    ops::i32_store8(vm, 0, l59, 30u32, 32i32)?;
                    l60 = l59;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l5, l6, host)?;
                    l61 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l62 = s_i32_1;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l62, 16u32, l57)?;
                    ops::i32_store(vm, 0, l62, 20u32, l58)?;
                    ops::i32_store(vm, 0, l62, 24u32, l60)?;
                    ops::i32_store(vm, 0, l62, 28u32, l61)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l55, l62, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store8(vm, 0, l64, 0u32, l51)?;
                    ops::i32_store(vm, 0, l64, 4u32, l53)?;
                    ops::i64_store(vm, 0, l64, 8u32, l54)?;
                    ops::i32_store(vm, 0, l64, 16u32, l63)?;
                    vm.deduct_1(host)?;
                    l65 = l64;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l65);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    break 'blk_5;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l66, 24u32)?;
            'blk_11: {
                if ops::i64_ne(s_i64_0, l3) != 0 {
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    l70 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l72 = s_i32_1;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7596496602415265101i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 7887331703136478574i64)?;
                    ops::i32_store8(vm, 0, l72, 32u32, 32i32)?;
                    l73 = l72;
                    l74 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 8390876208520243002i64)?;
                    ops::i32_store8(vm, 0, l75, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l75, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l75, 26u32, 103i32)?;
                    ops::i32_store8(vm, 0, l75, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l75, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l75, 29u32, 116i32)?;
                    ops::i32_store8(vm, 0, l75, 30u32, 32i32)?;
                    l76 = l75;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l5, l6, host)?;
                    l77 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
                    l78 = s_i32_1;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l78, 16u32, 7813781038013181216i64)?;
                    ops::i64_store(vm, 0, l78, 24u32, 7521962889601966945i64)?;
                    ops::i64_store(vm, 0, l78, 32u32, 8389750261356262944i64)?;
                    ops::i64_store(vm, 0, l78, 40u32, 2338340626399915808i64)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l79 = s_i32_2;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 17i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l79, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 7306085893296519023i64)?;
                    ops::i64_store(vm, 0, l79, 24u32, 7956009103105815662i64)?;
                    ops::i32_store8(vm, 0, l79, 32u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l78, l79, host)?;
                    l80 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l81 = s_i32_1;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l81, 16u32, l73)?;
                    ops::i32_store(vm, 0, l81, 20u32, l74)?;
                    ops::i32_store(vm, 0, l81, 24u32, l76)?;
                    ops::i32_store(vm, 0, l81, 28u32, l77)?;
                    ops::i32_store(vm, 0, l81, 32u32, l80)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l71, l81, host)?;
                    l82 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store8(vm, 0, l83, 0u32, l67)?;
                    ops::i32_store(vm, 0, l83, 4u32, l69)?;
                    ops::i64_store(vm, 0, l83, 8u32, l70)?;
                    ops::i32_store(vm, 0, l83, 16u32, l82)?;
                    l84 = l83;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l84);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 12usize, l0, l16, l40, l4, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l86 = l85;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l86);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l40 = l87;
            s_i32_1 = ops::i32_load(vm, 0, l85, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l41, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l42, 1i64, host)?;
            l42 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l85, 8u32)?;
            l16 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    'blk_13: {
        if ops::i64_eq(l42, 0i64) != 0 {
            l88 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            l91 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 2819364891623452233i64)?;
            ops::i32_store8(vm, 0, l93, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l93, 25u32, 110i32)?;
            ops::i32_store8(vm, 0, l93, 26u32, 117i32)?;
            ops::i32_store8(vm, 0, l93, 27u32, 109i32)?;
            ops::i32_store8(vm, 0, l93, 28u32, 32i32)?;
            l94 = l93;
            l95 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l96 = s_i32_1;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l96, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l96, 17u32, 39i32)?;
            ops::i32_store8(vm, 0, l96, 18u32, 32i32)?;
            ops::i32_store8(vm, 0, l96, 19u32, 97i32)?;
            ops::i32_store8(vm, 0, l96, 20u32, 116i32)?;
            ops::i32_store8(vm, 0, l96, 21u32, 32i32)?;
            l97 = l96;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l5, l6, host)?;
            l98 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 7306000180027157792i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 8386019601223347299i64)?;
            ops::i64_store(vm, 0, l99, 32u32, 8007528176368839712i64)?;
            ops::i64_store(vm, 0, l99, 40u32, 7019267257152857454i64)?;
            ops::i32_store8(vm, 0, l99, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l99, 49u32, 116i32)?;
            l100 = l99;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l101 = s_i32_1;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l101, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l101, 16u32, l94)?;
            ops::i32_store(vm, 0, l101, 20u32, l95)?;
            ops::i32_store(vm, 0, l101, 24u32, l97)?;
            ops::i32_store(vm, 0, l101, 28u32, l98)?;
            ops::i32_store(vm, 0, l101, 32u32, l100)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l92, l101, host)?;
            l102 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l103 = s_i32_0;
            ops::i32_store8(vm, 0, l103, 0u32, l88)?;
            ops::i32_store(vm, 0, l103, 4u32, l90)?;
            ops::i64_store(vm, 0, l103, 8u32, l91)?;
            ops::i32_store(vm, 0, l103, 16u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l104);
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l105 = s_i32_2;
    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
    l106 = s_i32_3;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 19i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 19i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l106, 16u32, 7955925892427179617i64)?;
    ops::i64_store(vm, 0, l106, 24u32, 7954807336914020716i64)?;
    ops::i32_store8(vm, 0, l106, 32u32, 117i32)?;
    ops::i32_store8(vm, 0, l106, 33u32, 109i32)?;
    ops::i32_store8(vm, 0, l106, 34u32, 32i32)?;
    l107 = l106;
    l108 = l2;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
    l109 = s_i32_3;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l109, 16u32, 7020095206286436154i64)?;
    ops::i32_store8(vm, 0, l109, 24u32, 114i32)?;
    ops::i32_store8(vm, 0, l109, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l109, 26u32, 116i32)?;
    ops::i32_store8(vm, 0, l109, 27u32, 105i32)?;
    ops::i32_store8(vm, 0, l109, 28u32, 111i32)?;
    ops::i32_store8(vm, 0, l109, 29u32, 110i32)?;
    l110 = l109;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l111 = s_i32_3;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l111, 16u32, l107)?;
    ops::i32_store(vm, 0, l111, 20u32, l108)?;
    ops::i32_store(vm, 0, l111, 24u32, l110)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l105, l111, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l16, s_i32_2, host)?;
    l112 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l113 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
            l116 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 32u32)?;
            l117 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l118 = s_i32_0;
            ops::i32_store8(vm, 0, l118, 0u32, l113)?;
            ops::i32_store(vm, 0, l118, 4u32, l115)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l118, 8u32, l116)?;
            ops::i32_store(vm, 0, l118, 16u32, l117)?;
            l119 = l118;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l119);
        } else {
        }
    }
    l120 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l41, host)?;
    l121 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
    l122 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l123 = s_i32_0;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    l124 = l123;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l125 = s_i32_0;
    ops::i32_store8(vm, 0, l125, 0u32, l120)?;
    ops::i32_store(vm, 0, l125, 4u32, l121)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l125, 8u32, l122)?;
    ops::i32_store(vm, 0, l125, 16u32, l124)?;
    l126 = l125;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l126);
    }

    #[inline(never)]
    pub fn f_e8f49aa90360(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i64, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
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
    let mut l88: i64 = 0i64;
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
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, 4i64, host)?;
    l7 = s_i64_0;
    l8 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l9 = s_i32_0;
    l10 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l8, l5, 0i32, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
                    l15 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l12)?;
                    ops::i32_store(vm, 0, l17, 4u32, l14)?;
                    ops::i64_store(vm, 0, l17, 8u32, l15)?;
                    ops::i32_store(vm, 0, l17, 16u32, l16)?;
                    l18 = l17;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l18);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
            l8 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l8, host)?;
            l19 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l19, 32u32)?;
            'blk_5: {
                if ops::i64_le_u(s_i64_0, l5) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l19, 32u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, l7) != 0 {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    l23 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l25, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l25, 24u32, 8386111998636879465i64)?;
                    ops::i32_store8(vm, 0, l25, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l25, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l25, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l25, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l25, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l25, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l25, 38u32, 32i32)?;
                    l26 = l25;
                    s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l27 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
                    l28 = s_i32_1;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l28, 16u32, 2334382385932429600i64)?;
                    ops::i32_store8(vm, 0, l28, 24u32, 39i32)?;
                    ops::i32_store8(vm, 0, l28, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l28, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l28, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l28, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l28, 29u32, 32i32)?;
                    l29 = l28;
                    l30 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 37i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l31, 16u32, 7162254444798156839i64)?;
                    ops::i64_store(vm, 0, l31, 24u32, 8461260271458215284i64)?;
                    ops::i32_store8(vm, 0, l31, 32u32, 109i32)?;
                    ops::i32_store8(vm, 0, l31, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l31, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l31, 35u32, 53i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l31, 36u32, 41i32)?;
                    l32 = l31;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l33 = s_i32_1;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l33, 16u32, l26)?;
                    ops::i32_store(vm, 0, l33, 20u32, l27)?;
                    ops::i32_store(vm, 0, l33, 24u32, l29)?;
                    ops::i32_store(vm, 0, l33, 28u32, l30)?;
                    ops::i32_store(vm, 0, l33, 32u32, l32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l33, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store8(vm, 0, l35, 0u32, l20)?;
                    ops::i32_store(vm, 0, l35, 4u32, l22)?;
                    ops::i64_store(vm, 0, l35, 8u32, l23)?;
                    ops::i32_store(vm, 0, l35, 16u32, l34)?;
                    l36 = l35;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l36);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l10, 1i64, host)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l37 = s_i32_0;
            l38 = 0i64;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(1i32) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l8, l5, 0i32, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
                            l43 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 24u32)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store8(vm, 0, l45, 0u32, l40)?;
                            ops::i32_store(vm, 0, l45, 4u32, l42)?;
                            ops::i64_store(vm, 0, l45, 8u32, l43)?;
                            ops::i32_store(vm, 0, l45, 16u32, l44)?;
                            l46 = l45;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l46);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_10: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l37, s_i32_1, host)?;
                            l37 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
                    l8 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_11: {
                        if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l47 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            l50 = l8;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 50i32, host)?;
                            l52 = s_i32_1;
                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                            ops::i32_store(vm, 0, l52, 4u32, 34i32)?;
                            ops::i32_store(vm, 0, l52, 8u32, 34i32)?;
                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l52, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l52, 24u32, 8387498146748311328i64)?;
                            ops::i64_store(vm, 0, l52, 32u32, 7019267257152860773i64)?;
                            ops::i64_store(vm, 0, l52, 40u32, 7235441194394743918i64)?;
                            ops::i32_store8(vm, 0, l52, 48u32, 101i32)?;
                            ops::i32_store8(vm, 0, l52, 49u32, 32i32)?;
                            l53 = l52;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
                            l54 = s_i32_1;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l54, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l54, 17u32, 101i32)?;
                            ops::i32_store8(vm, 0, l54, 18u32, 110i32)?;
                            ops::i32_store8(vm, 0, l54, 19u32, 117i32)?;
                            ops::i32_store8(vm, 0, l54, 20u32, 109i32)?;
                            ops::i32_store8(vm, 0, l54, 21u32, 32i32)?;
                            l55 = l54;
                            l56 = l2;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                            l57 = s_i32_1;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l57, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l57, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l57, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l57, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l57, 20u32, 32i32)?;
                            l58 = l57;
                            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                            l59 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                            l60 = s_i32_1;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l60, 16u32, l53)?;
                            ops::i32_store(vm, 0, l60, 20u32, l55)?;
                            ops::i32_store(vm, 0, l60, 24u32, l56)?;
                            ops::i32_store(vm, 0, l60, 28u32, l58)?;
                            ops::i32_store(vm, 0, l60, 32u32, l59)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l51, l60, host)?;
                            l61 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store8(vm, 0, l62, 0u32, l47)?;
                            ops::i32_store(vm, 0, l62, 4u32, l49)?;
                            ops::i64_store(vm, 0, l62, 8u32, l50)?;
                            ops::i32_store(vm, 0, l62, 16u32, l61)?;
                            l63 = l62;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l63);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l8, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, 1i64, host)?;
                            l8 = s_i64_0;
                            break 'blk_7;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 10usize, l0, l8, l37, l3, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l66 = l65;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l66);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l37 = l67;
                    s_i32_1 = ops::i32_load(vm, 0, l65, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l9, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l38, 1i64, host)?;
                    l38 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l65, 8u32)?;
                    l8 = s_i64_0;
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            'blk_14: {
                if ops::i64_eq(l38, 0i64) != 0 {
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    l71 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 38i32, host)?;
                    l73 = s_i32_1;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7022836374947523909i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 7596482355907357042i64)?;
                    ops::i32_store8(vm, 0, l73, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l73, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l73, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l73, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l73, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l73, 37u32, 32i32)?;
                    l74 = l73;
                    s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l75 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l76, 16u32, 2334382385932429600i64)?;
                    ops::i32_store8(vm, 0, l76, 24u32, 39i32)?;
                    ops::i32_store8(vm, 0, l76, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l76, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l76, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l76, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l76, 29u32, 32i32)?;
                    l77 = l76;
                    l78 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l79, 16u32, 39i32)?;
                    l80 = l79;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    vm.deduct_1(host)?;
                    l81 = s_i32_1;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l81, 16u32, l74)?;
                    ops::i32_store(vm, 0, l81, 20u32, l75)?;
                    ops::i32_store(vm, 0, l81, 24u32, l77)?;
                    ops::i32_store(vm, 0, l81, 28u32, l78)?;
                    ops::i32_store(vm, 0, l81, 32u32, l80)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l72, l81, host)?;
                    l82 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store8(vm, 0, l83, 0u32, l68)?;
                    ops::i32_store(vm, 0, l83, 4u32, l70)?;
                    ops::i64_store(vm, 0, l83, 8u32, l71)?;
                    ops::i32_store(vm, 0, l83, 16u32, l82)?;
                    l84 = l83;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l84);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_15: {
        if ops::i64_eq(l10, 0i64) != 0 {
            l85 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            l87 = l86;
            l88 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 31i32, host)?;
            l90 = s_i32_1;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l90, 16u32, 7234316393936875081i64)?;
            ops::i32_store8(vm, 0, l90, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l90, 25u32, 39i32)?;
            ops::i32_store8(vm, 0, l90, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l90, 27u32, 110i32)?;
            ops::i32_store8(vm, 0, l90, 28u32, 117i32)?;
            ops::i32_store8(vm, 0, l90, 29u32, 109i32)?;
            ops::i32_store8(vm, 0, l90, 30u32, 32i32)?;
            l91 = l90;
            l92 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l93, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l93, 17u32, 39i32)?;
            ops::i32_store8(vm, 0, l93, 18u32, 32i32)?;
            ops::i32_store8(vm, 0, l93, 19u32, 97i32)?;
            ops::i32_store8(vm, 0, l93, 20u32, 116i32)?;
            ops::i32_store8(vm, 0, l93, 21u32, 32i32)?;
            l94 = l93;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l95 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l96 = s_i32_1;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l96, 16u32, 2337207817282349088i64)?;
            ops::i64_store(vm, 0, l96, 24u32, 8319395776320135542i64)?;
            ops::i64_store(vm, 0, l96, 32u32, 7288830142023278651i64)?;
            ops::i32_store8(vm, 0, l96, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l96, 41u32, 117i32)?;
            ops::i32_store8(vm, 0, l96, 42u32, 109i32)?;
            ops::i32_store8(vm, 0, l96, 43u32, 32i32)?;
            l97 = l96;
            l98 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 8027138738490253370i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 8101242494674608242i64)?;
            ops::i32_store8(vm, 0, l99, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l99, 33u32, 121i32)?;
            ops::i32_store8(vm, 0, l99, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l99, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l99, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l99, 37u32, 117i32)?;
            ops::i32_store8(vm, 0, l99, 38u32, 109i32)?;
            l100 = l99;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l101 = s_i32_1;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l101, 16u32, l91)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l101, 20u32, l92)?;
            ops::i32_store(vm, 0, l101, 24u32, l94)?;
            ops::i32_store(vm, 0, l101, 28u32, l95)?;
            ops::i32_store(vm, 0, l101, 32u32, l97)?;
            ops::i32_store(vm, 0, l101, 36u32, l98)?;
            ops::i32_store(vm, 0, l101, 40u32, l100)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l89, l101, host)?;
            l102 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l103 = s_i32_0;
            ops::i32_store8(vm, 0, l103, 0u32, l85)?;
            ops::i32_store(vm, 0, l103, 4u32, l87)?;
            ops::i64_store(vm, 0, l103, 8u32, l88)?;
            ops::i32_store(vm, 0, l103, 16u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l104);
        } else {
        }
    }
    l105 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l9, host)?;
    l106 = s_i32_0;
    l107 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l108 = s_i32_0;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    l109 = l108;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l110 = s_i32_0;
    ops::i32_store8(vm, 0, l110, 0u32, l105)?;
    ops::i32_store(vm, 0, l110, 4u32, l106)?;
    ops::i64_store(vm, 0, l110, 8u32, l107)?;
    ops::i32_store(vm, 0, l110, 16u32, l109)?;
    l111 = l110;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l111);
    }

    #[inline(never)]
    pub fn f_4799812393f5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i64, p8: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i64 = p7;
    let mut l8: i64 = p8;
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l9 = s_i32_0;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l10 = s_i32_2;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 109i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, l10, l7, l8, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
            l15 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l12)?;
            ops::i32_store(vm, 0, l17, 4u32, l14)?;
            ops::i64_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 16u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l19 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
    l20 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
    l21 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l22, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, l20);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l21, l19, l20, l6, l7, l8, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i64_i64_ret_i32(vm, c_map, 6usize, l0, l21, l19, l6, l7, l8, host)?;
        }
    }
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_1), 10i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
    l26 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l3, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, l25, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
    l27 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l26, host)?;
    l28 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
    l29 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l27)?;
    ops::i32_store(vm, 0, l32, 4u32, l28)?;
    ops::i64_store(vm, 0, l32, 8u32, l29)?;
    ops::i32_store(vm, 0, l32, 16u32, l31)?;
    l33 = l32;
    vm.set_mapped_i32(g_map, 0usize, l9)?;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_42d343de846f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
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
    let mut l71: i64 = 0i64;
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
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 1i64, host)?;
    l9 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l10 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 18i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l11, 16u32, 118i32)?;
            ops::i32_store8(vm, 0, l11, 17u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l11, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    l15 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l17 = s_i32_1;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l17, 16u32, 7953748842491700562i64)?;
                    ops::i64_store(vm, 0, l17, 24u32, 8391171955405299828i64)?;
                    ops::i32_store8(vm, 0, l17, 32u32, 39i32)?;
                    ops::i32_store8(vm, 0, l17, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l17, 34u32, 98i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 33i32, host)?;
                    l18 = s_i32_2;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l18, 16u32, 8031079655592126053i64)?;
                    ops::i64_store(vm, 0, l18, 24u32, 2336353865880579440i64)?;
                    ops::i32_store8(vm, 0, l18, 32u32, 39i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    l19 = s_i32_1;
                    l20 = l10;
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
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l3, l4, host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l16, l24, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l12)?;
                    ops::i32_store(vm, 0, l26, 4u32, l14)?;
                    ops::i32_store(vm, 0, l26, 8u32, l15)?;
                    ops::i32_store(vm, 0, l26, 12u32, l25)?;
                    l27 = l26;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l27);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
            l28 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l28, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l28, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l28, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l28, 19u32, 117i32)?;
            ops::i32_store8(vm, 0, l28, 20u32, 99i32)?;
            ops::i32_store8(vm, 0, l28, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, l28, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l29, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l29, 17u32, 114i32)?;
                    ops::i32_store8(vm, 0, l29, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l29, 19u32, 110i32)?;
                    ops::i32_store8(vm, 0, l29, 20u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, l29, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l30 = s_i32_1;
                            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                            ops::i32_store(vm, 0, l30, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l30, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l30, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l30, 17u32, 121i32)?;
                            ops::i32_store8(vm, 0, l30, 18u32, 112i32)?;
                            ops::i32_store8(vm, 0, l30, 19u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, l30, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                    l31 = s_i32_1;
                                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                                    ops::i32_store(vm, 0, l31, 4u32, 4i32)?;
                                    ops::i32_store(vm, 0, l31, 8u32, 4i32)?;
                                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l31, 16u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l31, 17u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l31, 18u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l31, 19u32, 109i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, l31, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    l35 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 42i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 7953748842491700562i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 8391171955405299828i64)?;
                    ops::i64_store(vm, 0, l37, 32u32, 7310027630754013223i64)?;
                    ops::i32_store8(vm, 0, l37, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l37, 41u32, 39i32)?;
                    l38 = l37;
                    l39 = l10;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l40, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l40, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l40, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l40, 20u32, 32i32)?;
                    l41 = l40;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l3, l4, host)?;
                    l42 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l43 = s_i32_1;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l43, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l43, 16u32, l38)?;
                    ops::i32_store(vm, 0, l43, 20u32, l39)?;
                    ops::i32_store(vm, 0, l43, 24u32, l41)?;
                    ops::i32_store(vm, 0, l43, 28u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l36, l43, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l32)?;
                    ops::i32_store(vm, 0, l45, 4u32, l34)?;
                    ops::i32_store(vm, 0, l45, 8u32, l35)?;
                    ops::i32_store(vm, 0, l45, 12u32, l44)?;
                    l46 = l45;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l46);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_2 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 29i32, host)?;
    l47 = s_i32_3;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l47, 16u32, 7144715009547069025i64)?;
    ops::i32_store8(vm, 0, l47, 24u32, 111i32)?;
    ops::i32_store8(vm, 0, l47, 25u32, 110i32)?;
    ops::i32_store8(vm, 0, l47, 26u32, 115i32)?;
    ops::i32_store8(vm, 0, l47, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l47, 28u32, 39i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 10usize, l0, l9, s_i32_2, l47, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            l52 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l48, 32u32)?;
            l53 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l54 = s_i32_0;
            vm.memory_copy(0, 0, l54, l52, 44i32, host)?;
            ops::i64_store(vm, 0, l54, 0u32, l53)?;
            l55 = l54;
            s_i32_0 = ops::i32_load(vm, 0, l48, 40u32)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store8(vm, 0, l57, 0u32, l49)?;
            ops::i32_store(vm, 0, l57, 4u32, l51)?;
            ops::i32_store(vm, 0, l57, 8u32, l55)?;
            ops::i32_store(vm, 0, l57, 12u32, l56)?;
            l58 = l57;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l58);
        } else {
        }
    }
    l59 = l1;
    s_i64_1 = ops::i64_load(vm, 0, l48, 32u32)?;
    l60 = s_i64_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l61 = s_i32_1;
    vm.memory_copy(0, 0, l61, l59, 44i32, host)?;
    ops::i64_store(vm, 0, l61, 0u32, l60)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, l61, 0i32, host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l63 = l62;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l63);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 28u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l64, 0u32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 51i32, host)?;
            l65 = s_i32_2;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l65, 16u32, 8031079711208924769i64)?;
            ops::i64_store(vm, 0, l65, 24u32, 2336353865880579440i64)?;
            ops::i64_store(vm, 0, l65, 32u32, 2316948572428264231i64)?;
            ops::i64_store(vm, 0, l65, 40u32, 8386109743896421732i64)?;
            ops::i32_store8(vm, 0, l65, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l65, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l65, 50u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, s_i64_1, l65, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    l70 = l64;
                    s_i64_0 = ops::i64_load(vm, 0, l66, 24u32)?;
                    l71 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l72 = s_i32_0;
                    vm.memory_copy(0, 0, l72, l70, 44i32, host)?;
                    ops::i64_store(vm, 0, l72, 0u32, l71)?;
                    l73 = l72;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 32u32)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store8(vm, 0, l75, 0u32, l67)?;
                    ops::i32_store(vm, 0, l75, 4u32, l69)?;
                    ops::i32_store(vm, 0, l75, 8u32, l73)?;
                    ops::i32_store(vm, 0, l75, 12u32, l74)?;
                    l76 = l75;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l76);
                } else {
                }
            }
            l77 = l64;
            s_i64_0 = ops::i64_load(vm, 0, l66, 24u32)?;
            l78 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l79 = s_i32_0;
            vm.memory_copy(0, 0, l79, l77, 44i32, host)?;
            ops::i64_store(vm, 0, l79, 0u32, l78)?;
            l64 = l79;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l62, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_1), 12i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 13usize, s_i64_0, host)?;
    l80 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l80, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l80, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l6, l7, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l80, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l80, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l48, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l80, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l62, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l80, s_i32_1, host)?;
    l81 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l80, host)?;
    l82 = s_i32_0;
    l83 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
    l85 = l84;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store8(vm, 0, l86, 0u32, l81)?;
    ops::i32_store(vm, 0, l86, 4u32, l82)?;
    ops::i32_store(vm, 0, l86, 8u32, l83)?;
    ops::i32_store(vm, 0, l86, 12u32, l85)?;
    l87 = l86;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l87);
    }

    #[inline(never)]
    pub fn f_0679a393eccc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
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
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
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
    let mut l167: i64 = 0i64;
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
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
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
    l8 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 1i64, host)?;
    l9 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l15, 24u32, 7021781887175975968i64)?;
            ops::i64_store(vm, 0, l15, 32u32, 8387498147943770484i64)?;
            ops::i64_store(vm, 0, l15, 40u32, 2837959839750058597i64)?;
            ops::i32_store8(vm, 0, l15, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l15, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l15, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 51u32, 32i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            l17 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 16u32, l16)?;
            ops::i32_store(vm, 0, l18, 20u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l10)?;
            ops::i32_store(vm, 0, l20, 4u32, l12)?;
            ops::i32_store(vm, 0, l20, 8u32, l13)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l9, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 7021781887175975968i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 8387498147943770484i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 2837959839750058597i64)?;
            ops::i32_store8(vm, 0, l28, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l28, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l28, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l28, 51u32, 32i32)?;
            l29 = l28;
            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l31, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l31, 16u32, l29)?;
            ops::i32_store(vm, 0, l31, 20u32, l30)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l23)?;
            ops::i32_store(vm, 0, l33, 4u32, l25)?;
            ops::i32_store(vm, 0, l33, 8u32, l26)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l34));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l35 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l36 = s_i32_1;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l36, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l36, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l36, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l36, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l36, 20u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            l40 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l42, 16u32, 7953748842491700562i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 8391171955405299828i64)?;
            ops::i64_store(vm, 0, l42, 32u32, 2338042707166961703i64)?;
            ops::i64_store(vm, 0, l42, 40u32, 8386019334668251175i64)?;
            ops::i32_store8(vm, 0, l42, 48u32, 32i32)?;
            l43 = l42;
            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l44 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l45, 16u32, l43)?;
            ops::i32_store(vm, 0, l45, 20u32, l44)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l41, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l37)?;
            ops::i32_store(vm, 0, l47, 4u32, l39)?;
            ops::i32_store(vm, 0, l47, 8u32, l40)?;
            ops::i32_store(vm, 0, l47, 12u32, l46)?;
            l48 = l47;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l48));
        } else {
        }
    }
    l49 = l6;
    l50 = l7;
    l51 = l9;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l52 = s_i32_1;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l52, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l52, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l52, 18u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l35, l52, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l54, 47i32, host)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l56, 16u32, 58i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l54, l56, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    'blk_7: {
                        if l6 != 0 {
                            l57 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l58 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            l59 = l58;
                            l60 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l62 = s_i32_1;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l62, 16u32, 8295758535559373123i64)?;
                            ops::i64_store(vm, 0, l62, 24u32, 7070784895733425520i64)?;
                            ops::i64_store(vm, 0, l62, 32u32, 4620757157403980911i64)?;
                            ops::i32_store8(vm, 0, l62, 40u32, 100i32)?;
                            ops::i32_store8(vm, 0, l62, 41u32, 99i32)?;
                            ops::i32_store8(vm, 0, l62, 42u32, 39i32)?;
                            ops::i32_store8(vm, 0, l62, 43u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                            l63 = s_i32_2;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 8532478939282696548i64)?;
                            ops::i64_store(vm, 0, l63, 24u32, 7955925832447369317i64)?;
                            ops::i64_store(vm, 0, l63, 32u32, 8462306719923333484i64)?;
                            ops::i32_store8(vm, 0, l63, 40u32, 98i32)?;
                            ops::i32_store8(vm, 0, l63, 41u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l62, l63, host)?;
                            l64 = s_i32_1;
                            l65 = l35;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                            l66 = s_i32_1;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l66, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l66, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l66, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l66, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l66, 20u32, 32i32)?;
                            l67 = l66;
                            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
                            l68 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l69 = s_i32_1;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l69, 16u32, l64)?;
                            ops::i32_store(vm, 0, l69, 20u32, l65)?;
                            ops::i32_store(vm, 0, l69, 24u32, l67)?;
                            ops::i32_store(vm, 0, l69, 28u32, l68)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l61, l69, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store8(vm, 0, l71, 0u32, l57)?;
                            ops::i32_store(vm, 0, l71, 4u32, l59)?;
                            ops::i32_store(vm, 0, l71, 8u32, l60)?;
                            ops::i32_store(vm, 0, l71, 12u32, l70)?;
                            l72 = l71;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l54, host)?;
                    l73 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
                    vm.deduct_1(host)?;
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l74 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                            l76 = l75;
                            l77 = l1;
                            s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
                            l78 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store8(vm, 0, l79, 0u32, l74)?;
                            ops::i32_store(vm, 0, l79, 4u32, l76)?;
                            ops::i32_store(vm, 0, l79, 8u32, l77)?;
                            ops::i32_store(vm, 0, l79, 12u32, l78)?;
                            l80 = l79;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l80));
                        } else {
                        }
                    }
                    l49 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                    l50 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l9, 1i64, host)?;
                    l51 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_9: {
        if ops::i64_ge_u(l51, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l81 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            l84 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l86 = s_i32_1;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l86, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l86, 24u32, 7021781887175975968i64)?;
            ops::i64_store(vm, 0, l86, 32u32, 8387498147943770484i64)?;
            ops::i64_store(vm, 0, l86, 40u32, 2837959839750058597i64)?;
            ops::i32_store8(vm, 0, l86, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l86, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l86, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l86, 51u32, 32i32)?;
            l87 = l86;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            l88 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l89 = s_i32_1;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l89, 16u32, l87)?;
            ops::i32_store(vm, 0, l89, 20u32, l88)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l85, l89, host)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l81)?;
            ops::i32_store(vm, 0, l91, 4u32, l83)?;
            ops::i32_store(vm, 0, l91, 8u32, l84)?;
            ops::i32_store(vm, 0, l91, 12u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l92));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l51, host)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l94 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            l96 = l95;
            l97 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 7021781887175975968i64)?;
            ops::i64_store(vm, 0, l99, 32u32, 8387498147943770484i64)?;
            ops::i64_store(vm, 0, l99, 40u32, 2837959839750058597i64)?;
            ops::i32_store8(vm, 0, l99, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l99, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l99, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l99, 51u32, 32i32)?;
            l100 = l99;
            s_i64_1 = ops::i64_load(vm, 0, l93, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l93, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l101 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l102 = s_i32_1;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l102, 16u32, l100)?;
            ops::i32_store(vm, 0, l102, 20u32, l101)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l98, l102, host)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l94)?;
            ops::i32_store(vm, 0, l104, 4u32, l96)?;
            ops::i32_store(vm, 0, l104, 8u32, l97)?;
            ops::i32_store(vm, 0, l104, 12u32, l103)?;
            l105 = l104;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l105));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
    l106 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
    l107 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l108 = s_i32_1;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l108, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l108, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l108, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l108, 19u32, 110i32)?;
    ops::i32_store8(vm, 0, l108, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l106, l108, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l109 = s_i32_1;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l109, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l109, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l109, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l109, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l106, l109, host)?;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l110 = s_i32_4;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l110, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l110, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l110, 19u32, 101i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l106, l110, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l51, 1i32, s_i32_3, l49, l50, l5, l107, l3, l4, host)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
            l113 = s_i32_0;
            l114 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l111, 8u32)?;
            l115 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l116 = s_i32_0;
            vm.memory_copy(0, 0, l116, l114, 44i32, host)?;
            ops::i64_store(vm, 0, l116, 0u32, l115)?;
            l117 = l116;
            s_i32_0 = ops::i32_load(vm, 0, l111, 16u32)?;
            l118 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store8(vm, 0, l119, 0u32, l112)?;
            ops::i32_store(vm, 0, l119, 4u32, l113)?;
            ops::i32_store(vm, 0, l119, 8u32, l117)?;
            ops::i32_store(vm, 0, l119, 12u32, l118)?;
            l120 = l119;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l120));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l121 = s_i32_1;
    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
    ops::i32_store(vm, 0, l121, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l121, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l121, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l121, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l121, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l121, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l121, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l121, 21u32, 116i32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l106, l121, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 14usize, l0, l51, 1i32, l49, l50, l5, l107, l3, l4, host)?;
            l122 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
            l124 = s_i32_0;
            l125 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l122, 8u32)?;
            l126 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l127 = s_i32_0;
            vm.memory_copy(0, 0, l127, l125, 44i32, host)?;
            ops::i64_store(vm, 0, l127, 0u32, l126)?;
            l128 = l127;
            s_i32_0 = ops::i32_load(vm, 0, l122, 16u32)?;
            l129 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store8(vm, 0, l130, 0u32, l123)?;
            ops::i32_store(vm, 0, l130, 4u32, l124)?;
            ops::i32_store(vm, 0, l130, 8u32, l128)?;
            ops::i32_store(vm, 0, l130, 12u32, l129)?;
            l131 = l130;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l131));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l132 = s_i32_1;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l132, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l132, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l132, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l132, 19u32, 109i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l106, l132, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 15usize, l0, l51, 1i32, l49, l50, l5, l107, l3, l4, host)?;
            l133 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l133, 0u32)?;
            l134 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l133, 4u32)?;
            l135 = s_i32_0;
            l136 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l133, 8u32)?;
            l137 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l138 = s_i32_0;
            vm.memory_copy(0, 0, l138, l136, 44i32, host)?;
            ops::i64_store(vm, 0, l138, 0u32, l137)?;
            l139 = l138;
            s_i32_0 = ops::i32_load(vm, 0, l133, 16u32)?;
            l140 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l141 = s_i32_0;
            ops::i32_store8(vm, 0, l141, 0u32, l134)?;
            ops::i32_store(vm, 0, l141, 4u32, l135)?;
            ops::i32_store(vm, 0, l141, 8u32, l139)?;
            ops::i32_store(vm, 0, l141, 12u32, l140)?;
            l142 = l141;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l142));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l143 = s_i32_1;
    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
    ops::i32_store(vm, 0, l143, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l143, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l143, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l143, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l106, l143, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l144 = l0;
            l145 = l1;
            l146 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l147 = s_i32_0;
            vm.memory_copy(0, 0, l147, l145, 44i32, host)?;
            ops::i64_store(vm, 0, l147, 0u32, l146)?;
            l148 = l147;
            l149 = 1i32;
            l150 = l49;
            l151 = l50;
            l152 = l5;
            l153 = l4;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            let __t0 = l144;
            let __t1 = l148;
            let __t2 = l149;
            let __t3 = l150;
            let __t4 = l151;
            let __t5 = l152;
            let __t6 = l153;
            return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(c_map, 17usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6);
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
    l154 = s_i32_3;
    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
    ops::i32_store(vm, 0, l154, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l154, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l154, 16u32, 8081463732040132193i64)?;
    ops::i32_store8(vm, 0, l154, 24u32, 117i32)?;
    ops::i32_store8(vm, 0, l154, 25u32, 98i32)?;
    ops::i32_store8(vm, 0, l154, 26u32, 39i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 18usize, l0, l51, l107, l154, host)?;
    l155 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l156 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l157 = s_i32_0;
            ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
            ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
            l158 = l157;
            l159 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l155, 32u32)?;
            l160 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l161 = s_i32_0;
            vm.memory_copy(0, 0, l161, l159, 44i32, host)?;
            ops::i64_store(vm, 0, l161, 0u32, l160)?;
            l162 = l161;
            s_i32_0 = ops::i32_load(vm, 0, l155, 40u32)?;
            l163 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l164 = s_i32_0;
            ops::i32_store8(vm, 0, l164, 0u32, l156)?;
            ops::i32_store(vm, 0, l164, 4u32, l158)?;
            ops::i32_store(vm, 0, l164, 8u32, l162)?;
            ops::i32_store(vm, 0, l164, 12u32, l163)?;
            l165 = l164;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l165));
        } else {
        }
    }
    l166 = l1;
    s_i64_1 = ops::i64_load(vm, 0, l155, 32u32)?;
    l167 = s_i64_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l168 = s_i32_1;
    vm.memory_copy(0, 0, l168, l166, 44i32, host)?;
    ops::i64_store(vm, 0, l168, 0u32, l167)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l0, l168, 0i32, host)?;
    l169 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l170 = l169;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l170));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l169, 8u32)?;
    l171 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l171, 28u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l171, 0u32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l172 = s_i32_2;
            ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
            ops::i32_store(vm, 0, l172, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l172, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l172, 16u32, 8081463732040132193i64)?;
            ops::i64_store(vm, 0, l172, 24u32, 8317708033331782261i64)?;
            ops::i64_store(vm, 0, l172, 32u32, 7162240872957763956i64)?;
            ops::i64_store(vm, 0, l172, 40u32, 7957695015158964588i64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l0, s_i64_1, l172, host)?;
            l173 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l173, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l174 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l175 = s_i32_0;
                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                    l176 = l175;
                    l177 = l171;
                    s_i64_0 = ops::i64_load(vm, 0, l173, 24u32)?;
                    l178 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l179 = s_i32_0;
                    vm.memory_copy(0, 0, l179, l177, 44i32, host)?;
                    ops::i64_store(vm, 0, l179, 0u32, l178)?;
                    l180 = l179;
                    s_i32_0 = ops::i32_load(vm, 0, l173, 32u32)?;
                    l181 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l182 = s_i32_0;
                    ops::i32_store8(vm, 0, l182, 0u32, l174)?;
                    ops::i32_store(vm, 0, l182, 4u32, l176)?;
                    ops::i32_store(vm, 0, l182, 8u32, l180)?;
                    ops::i32_store(vm, 0, l182, 12u32, l181)?;
                    l183 = l182;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l183));
                } else {
                }
            }
            l184 = l171;
            s_i64_0 = ops::i64_load(vm, 0, l173, 24u32)?;
            l185 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l186 = s_i32_0;
            vm.memory_copy(0, 0, l186, l184, 44i32, host)?;
            ops::i64_store(vm, 0, l186, 0u32, l185)?;
            l171 = l186;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l169, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_1), 12i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 21usize, s_i64_0, host)?;
    l187 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l187, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l187, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l49, l50, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l187, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l155, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l187, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l155, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l187, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l169, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l187, s_i32_1, host)?;
    l188 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l187, host)?;
    l189 = s_i32_0;
    l190 = l171;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l191 = s_i32_0;
    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
    l192 = l191;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l193 = s_i32_0;
    ops::i32_store8(vm, 0, l193, 0u32, l188)?;
    ops::i32_store(vm, 0, l193, 4u32, l189)?;
    ops::i32_store(vm, 0, l193, 8u32, l190)?;
    ops::i32_store(vm, 0, l193, 12u32, l192)?;
    l194 = l193;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l194));
    }

    #[inline(never)]
    pub fn f_0679a393eccc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0679a393eccc_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_92f07e9e1133_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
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
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 24u32)?;
    l8 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 32u32)?;
    l9 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 50i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l15, 24u32, 8531344011538953248i64)?;
            ops::i64_store(vm, 0, l15, 32u32, 7020095206286453861i64)?;
            ops::i64_store(vm, 0, l15, 40u32, 6998715245723410802i64)?;
            ops::i32_store8(vm, 0, l15, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 49u32, 32i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l17 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 16u32, l16)?;
            ops::i32_store(vm, 0, l18, 20u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l10)?;
            ops::i32_store(vm, 0, l20, 4u32, l12)?;
            ops::i32_store(vm, 0, l20, 8u32, l13)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
    l23 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l24 = s_i32_1;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l24, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l24, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l24, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l24, 19u32, 110i32)?;
    ops::i32_store8(vm, 0, l24, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l24, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l25, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l25, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l25, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l25, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l25, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l26 = s_i32_4;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l26, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l26, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l26, 18u32, 112i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l26, 19u32, 101i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 7usize, l0, l6, 0i32, s_i32_3, l3, l4, l2, l23, l8, l9, host)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l29 = s_i32_0;
            l30 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
            l31 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l32 = s_i32_0;
            vm.memory_copy(0, 0, l32, l30, 44i32, host)?;
            ops::i64_store(vm, 0, l32, 0u32, l31)?;
            l33 = l32;
            s_i32_0 = ops::i32_load(vm, 0, l27, 16u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l28)?;
            ops::i32_store(vm, 0, l35, 4u32, l29)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
    l37 = s_i32_1;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l37, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l37, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l37, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l37, 19u32, 117i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l37, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l37, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l37, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l6, 0i32, l3, l4, l2, l23, l8, l9, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l40 = s_i32_0;
            l41 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l43 = s_i32_0;
            vm.memory_copy(0, 0, l43, l41, 44i32, host)?;
            ops::i64_store(vm, 0, l43, 0u32, l42)?;
            l44 = l43;
            s_i32_0 = ops::i32_load(vm, 0, l38, 16u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l39)?;
            ops::i32_store(vm, 0, l46, 4u32, l40)?;
            ops::i32_store(vm, 0, l46, 8u32, l44)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l47));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l48, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l48, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l48, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l48, 19u32, 109i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l48, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l6, 0i32, l3, l4, l2, l23, l8, l9, host)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
            l51 = s_i32_0;
            l52 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l49, 8u32)?;
            l53 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l54 = s_i32_0;
            vm.memory_copy(0, 0, l54, l52, 44i32, host)?;
            ops::i64_store(vm, 0, l54, 0u32, l53)?;
            l55 = l54;
            s_i32_0 = ops::i32_load(vm, 0, l49, 16u32)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store8(vm, 0, l57, 0u32, l50)?;
            ops::i32_store(vm, 0, l57, 4u32, l51)?;
            ops::i32_store(vm, 0, l57, 8u32, l55)?;
            ops::i32_store(vm, 0, l57, 12u32, l56)?;
            l58 = l57;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l59 = s_i32_1;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l59, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l59, 17u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l59, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l60 = s_i32_1;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l60, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l60, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l60, 18u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l60, host)?;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            l63 = l62;
            l64 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l66 = s_i32_1;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l66, 16u32, 39i32)?;
            l67 = l66;
            l68 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
            l69 = s_i32_1;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l69, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l69, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l69, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l69, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l69, 20u32, 32i32)?;
            l70 = l69;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l71 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
            l72 = s_i32_1;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l72, 16u32, 8246126602240748832i64)?;
            ops::i64_store(vm, 0, l72, 24u32, 7809558848685302629i64)?;
            ops::i64_store(vm, 0, l72, 32u32, 8241987967223341164i64)?;
            ops::i32_store8(vm, 0, l72, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l72, 41u32, 116i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l72, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l72, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l72, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l72, 45u32, 115i32)?;
            l73 = l72;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l74, 16u32, l67)?;
            ops::i32_store(vm, 0, l74, 20u32, l68)?;
            ops::i32_store(vm, 0, l74, 24u32, l70)?;
            ops::i32_store(vm, 0, l74, 28u32, l71)?;
            ops::i32_store(vm, 0, l74, 32u32, l73)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l65, l74, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l61)?;
            ops::i32_store(vm, 0, l76, 4u32, l63)?;
            ops::i32_store(vm, 0, l76, 8u32, l64)?;
            ops::i32_store(vm, 0, l76, 12u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l77));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l78 = s_i32_1;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l78, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l78, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l78, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l78, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l79 = s_i32_1;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l79, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l79, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l79, 18u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l79, host)?;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            l83 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l85 = s_i32_1;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l85, 16u32, 39i32)?;
            l86 = l85;
            l87 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
            l88 = s_i32_1;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 5i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l88, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l88, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l88, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l88, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l88, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l88, 20u32, 32i32)?;
            l89 = l88;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l90 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
            l91 = s_i32_1;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l91, 16u32, 7017575154564950304i64)?;
            ops::i64_store(vm, 0, l91, 24u32, 3272818884425690476i64)?;
            ops::i64_store(vm, 0, l91, 32u32, 7236828443334962799i64)?;
            ops::i32_store8(vm, 0, l91, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l91, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l91, 42u32, 105i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l92 = s_i32_2;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 7234319696884687219i64)?;
            ops::i64_store(vm, 0, l92, 24u32, 8459008514595250464i64)?;
            ops::i64_store(vm, 0, l92, 32u32, 7791350979342919020i64)?;
            ops::i32_store8(vm, 0, l92, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l92, 41u32, 118i32)?;
            ops::i32_store8(vm, 0, l92, 42u32, 101i32)?;
            ops::i32_store8(vm, 0, l92, 43u32, 108i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l91, l92, host)?;
            l93 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l94, 16u32, l86)?;
            ops::i32_store(vm, 0, l94, 20u32, l87)?;
            ops::i32_store(vm, 0, l94, 24u32, l89)?;
            ops::i32_store(vm, 0, l94, 28u32, l90)?;
            ops::i32_store(vm, 0, l94, 32u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l84, l94, host)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l80)?;
            ops::i32_store(vm, 0, l96, 4u32, l82)?;
            ops::i32_store(vm, 0, l96, 8u32, l83)?;
            ops::i32_store(vm, 0, l96, 12u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l97));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l98 = s_i32_1;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l98, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l98, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l98, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l98, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l98, 20u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l98, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l99 = l0;
            l100 = l1;
            l101 = l6;
            l102 = l8;
            l103 = l9;
            l104 = l2;
            l105 = l3;
            l106 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t0 = l99;
            let __t1 = l100;
            let __t2 = l101;
            let __t3 = l102;
            let __t4 = l103;
            let __t5 = l104;
            let __t6 = l105;
            let __t7 = l106;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(c_map, 11usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l107 = s_i32_1;
    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
    ops::i32_store(vm, 0, l107, 4u32, 3i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l107, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l107, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l107, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l107, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l107, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l108 = l0;
            l109 = l1;
            l110 = l6;
            l111 = l8;
            l112 = l9;
            l113 = l2;
            l114 = l3;
            l115 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t8 = l108;
            let __t9 = l109;
            let __t10 = l110;
            let __t11 = l111;
            let __t12 = l112;
            let __t13 = l113;
            let __t14 = l114;
            let __t15 = l115;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(c_map, 12usize, __t8, __t9, __t10, __t11, __t12, __t13, __t14, __t15);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l116 = s_i32_1;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l116, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l116, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l22, l116, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l117 = l0;
            l118 = l1;
            l119 = 0i32;
            l120 = l3;
            l121 = l4;
            l122 = l2;
            l123 = l9;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t16 = l117;
            let __t17 = l118;
            let __t18 = l119;
            let __t19 = l120;
            let __t20 = l121;
            let __t21 = l122;
            let __t22 = l123;
            return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(c_map, 14usize, __t16, __t17, __t18, __t19, __t20, __t21, __t22);
        } else {
        }
    }
    l124 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l126 = l125;
    l127 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l128 = s_i32_0;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l129 = s_i32_1;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 28i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 28i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l129, 16u32, 8386658464824651349i64)?;
    ops::i64_store(vm, 0, l129, 24u32, 7795010154040157285i64)?;
    ops::i64_store(vm, 0, l129, 32u32, 7741533967079536229i64)?;
    ops::i32_store8(vm, 0, l129, 40u32, 101i32)?;
    ops::i32_store8(vm, 0, l129, 41u32, 110i32)?;
    ops::i32_store8(vm, 0, l129, 42u32, 32i32)?;
    ops::i32_store8(vm, 0, l129, 43u32, 39i32)?;
    l130 = l129;
    l131 = l22;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l132 = s_i32_1;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l132, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l132, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l132, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l132, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l132, 20u32, 32i32)?;
    l133 = l132;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
    l134 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l135 = s_i32_1;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l135, 16u32, l130)?;
    ops::i32_store(vm, 0, l135, 20u32, l131)?;
    ops::i32_store(vm, 0, l135, 24u32, l133)?;
    ops::i32_store(vm, 0, l135, 28u32, l134)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l128, l135, host)?;
    l136 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i32_store8(vm, 0, l137, 0u32, l124)?;
    ops::i32_store(vm, 0, l137, 4u32, l126)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l137, 8u32, l127)?;
    ops::i32_store(vm, 0, l137, 12u32, l136)?;
    l138 = l137;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l138));
    }

    #[inline(never)]
    pub fn f_92f07e9e1133(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_92f07e9e1133_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d0a9a0dd115a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 0i32;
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
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    l13 = l12;
    l14 = 0i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    l15 = s_i32_0;
    l16 = l0;
    l17 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l3)?;
    ops::i32_store(vm, 0, l18, 4u32, l5)?;
    ops::i32_store(vm, 0, l18, 8u32, l7)?;
    ops::i32_store(vm, 0, l18, 12u32, l9)?;
    ops::i32_store(vm, 0, l18, 16u32, l11)?;
    ops::i32_store(vm, 0, l18, 20u32, l13)?;
    ops::i32_store8(vm, 0, l18, 24u32, l14)?;
    ops::i32_store(vm, 0, l18, 28u32, l15)?;
    ops::i64_store(vm, 0, l18, 32u32, l16)?;
    ops::i32_store(vm, 0, l18, 40u32, l17)?;
    l19 = l18;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_0de5a761a9bb_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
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
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, 0i64, 1i32, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l2, 24u32)?;
            l4 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l3;
            let __t1 = l4;
            return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 16u32)?;
    l8 = s_i64_0;
    l9 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l11)?;
    l10 = l12;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l8, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l8, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 18i32, host)?;
                    l13 = s_i32_1;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l13, 16u32, 110i32)?;
                    ops::i32_store8(vm, 0, l13, 17u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l13, host)?;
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l8, host)?;
            l14 = s_i32_0;
            'blk_5: {
                if l6 != 0 {
                    l15 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 41i32, host)?;
                    l17 = s_i32_1;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 25i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 25i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l17, 16u32, 2316929815529142823i64)?;
                    ops::i64_store(vm, 0, l17, 24u32, 8532478939282696548i64)?;
                    ops::i64_store(vm, 0, l17, 32u32, 8390046051173867621i64)?;
                    ops::i32_store8(vm, 0, l17, 40u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l18 = s_i32_2;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l18, 16u32, 2334382368483537520i64)?;
                    ops::i64_store(vm, 0, l18, 24u32, 7162240871666249255i64)?;
                    ops::i64_store(vm, 0, l18, 32u32, 7957695015158964588i64)?;
                    ops::i32_store8(vm, 0, l18, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l18, 41u32, 97i32)?;
                    ops::i32_store8(vm, 0, l18, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l18, 43u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l17, l18, host)?;
                    l19 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l14, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l14, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l20 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l21 = s_i32_1;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l21, 16u32, l19)?;
                    ops::i32_store(vm, 0, l21, 20u32, l20)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l16, l21, host)?;
                    l22 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t2 = l15;
                    let __t3 = l22;
                    return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t2, __t3);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l8, 1i64, host)?;
            l23 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l26 = s_i32_1;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l26, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l26, 24u32, 7377213297610813472i64)?;
                    ops::i64_store(vm, 0, l26, 32u32, 2842736904128062836i64)?;
                    ops::i32_store8(vm, 0, l26, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l26, 41u32, 97i32)?;
                    ops::i32_store8(vm, 0, l26, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l26, 43u32, 32i32)?;
                    l27 = l26;
                    s_i64_1 = ops::i64_load(vm, 0, l14, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l14, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l28 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 16u32, l27)?;
                    ops::i32_store(vm, 0, l29, 20u32, l28)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l25, l29, host)?;
                    l30 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t4 = l24;
                    let __t5 = l30;
                    return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t4, __t5);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l23, host)?;
            l31 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l32 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 54i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l34, 24u32, 7021238698534596128i64)?;
                    ops::i64_store(vm, 0, l34, 32u32, 2335244368633423203i64)?;
                    ops::i64_store(vm, 0, l34, 40u32, 7937348543964276321i64)?;
                    ops::i32_store8(vm, 0, l34, 48u32, 115i32)?;
                    ops::i32_store8(vm, 0, l34, 49u32, 39i32)?;
                    ops::i32_store8(vm, 0, l34, 50u32, 32i32)?;
                    ops::i32_store8(vm, 0, l34, 51u32, 97i32)?;
                    ops::i32_store8(vm, 0, l34, 52u32, 116i32)?;
                    ops::i32_store8(vm, 0, l34, 53u32, 32i32)?;
                    l35 = l34;
                    s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l36 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l37, 16u32, l35)?;
                    ops::i32_store(vm, 0, l37, 20u32, l36)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l33, l37, host)?;
                    l38 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t6 = l32;
                    let __t7 = l38;
                    return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t6, __t7);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, s_i32_0, s_i64_1, s_i64_2, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l40 = l23;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                    l41 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t8 = l40;
                    let __t9 = l41;
                    return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t8, __t9);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l23, 1i64, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 38i32, host)?;
            l42 = s_i32_2;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l42, 16u32, 7937348543964276321i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 7020095206286436211i64)?;
            ops::i32_store8(vm, 0, l42, 32u32, 114i32)?;
            ops::i32_store8(vm, 0, l42, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l42, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l42, 35u32, 105i32)?;
            ops::i32_store8(vm, 0, l42, 36u32, 111i32)?;
            ops::i32_store8(vm, 0, l42, 37u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l0, s_i64_1, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l43, 24u32)?;
                    l44 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 32u32)?;
                    l45 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t10 = l44;
                    let __t11 = l45;
                    return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t10, __t11);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l43, 24u32)?;
            l8 = s_i64_0;
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 16u32, l46)?;
            s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l47, s_i32_1, host)?;
            l10 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 32i64, host)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l49 = s_i32_0;
    l50 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    l51 = l52;
    vm.deduct_1(host)?;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_10;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l8, 0i64, 1i32, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
                    l54 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 24u32)?;
                    l55 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t12 = l54;
                    let __t13 = l55;
                    return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t12, __t13);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 8u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    'blk_14: {
                        if l6 != 0 {
                            l56 = l8;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 43i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l57, 16u32, 8386093285582599492i64)?;
                            ops::i64_store(vm, 0, l57, 24u32, 7161919814584705125i64)?;
                            ops::i64_store(vm, 0, l57, 32u32, 8386658473162842151i64)?;
                            ops::i32_store8(vm, 0, l57, 40u32, 105i32)?;
                            ops::i32_store8(vm, 0, l57, 41u32, 118i32)?;
                            ops::i32_store8(vm, 0, l57, 42u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 35i32, host)?;
                            l58 = s_i32_1;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l58, 16u32, 2334397804646326816i64)?;
                            ops::i64_store(vm, 0, l58, 24u32, 8386109743896421732i64)?;
                            ops::i32_store8(vm, 0, l58, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l58, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l58, 34u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                            l59 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t14 = l56;
                            let __t15 = l59;
                            return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t14, __t15);
                        } else {
                        }
                    }
                    l6 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 12u32)?;
                    l7 = s_i32_0;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
            l8 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_15: {
                if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    break 'blk_10;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l8, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 19i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l61, 16u32, 117i32)?;
                    ops::i32_store8(vm, 0, l61, 17u32, 115i32)?;
                    ops::i32_store8(vm, 0, l61, 18u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l61, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    'blk_18: {
                        if l6 != 0 {
                            l62 = l8;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 41i32, host)?;
                            l64 = s_i32_1;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l64, 16u32, 2316929815529142823i64)?;
                            ops::i64_store(vm, 0, l64, 24u32, 8532478939282696548i64)?;
                            ops::i64_store(vm, 0, l64, 32u32, 8390046051173867621i64)?;
                            ops::i32_store8(vm, 0, l64, 40u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 40i32, host)?;
                            l65 = s_i32_2;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l65, 16u32, 2334382368483537520i64)?;
                            ops::i64_store(vm, 0, l65, 24u32, 7883867976266642727i64)?;
                            ops::i64_store(vm, 0, l65, 32u32, 2338600898532634480i64)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l64, l65, host)?;
                            l66 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l60, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l60, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                            l67 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                            l68 = s_i32_1;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l68, 16u32, l66)?;
                            ops::i32_store(vm, 0, l68, 20u32, l67)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l63, l68, host)?;
                            l69 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t16 = l62;
                            let __t17 = l69;
                            return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t16, __t17);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l53, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l0, l8, s_i32_2, host)?;
                    l70 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l70, 16u32)?;
                            l71 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l70, 24u32)?;
                            l72 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t18 = l71;
                            let __t19 = l72;
                            return dispatch.tail_step_p_i64_i32_ret_i32(c_map, 2usize, __t18, __t19);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l70, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l48, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l70, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l49, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l50, 1i64, host)?;
                    l50 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l70, 16u32)?;
                    l8 = s_i64_0;
                    continue 'blk_11;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_20: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_21: {
                        if ops::i64_eq(l50, 0i64) != 0 {
                            s_i32_0 = ops::i32_eqz(l9);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                            l51 = s_i32_0;
                        }
                    }
                } else {
                }
            }
            break 'blk_10;
            break 'blk_11;
        }
    }
    l73 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l5, host)?;
    l74 = s_i32_0;
    l75 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l48, host)?;
    l76 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l49, host)?;
    l77 = s_i32_0;
    l78 = l51;
    l79 = l6;
    l80 = l7;
    l81 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    l83 = l82;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
    l84 = s_i32_0;
    ops::i32_store8(vm, 0, l84, 0u32, l73)?;
    ops::i32_store(vm, 0, l84, 4u32, l74)?;
    ops::i32_store(vm, 0, l84, 8u32, l75)?;
    ops::i32_store(vm, 0, l84, 12u32, l76)?;
    ops::i32_store(vm, 0, l84, 16u32, l77)?;
    ops::i32_store(vm, 0, l84, 20u32, l78)?;
    ops::i32_store8(vm, 0, l84, 24u32, l79)?;
    ops::i32_store(vm, 0, l84, 28u32, l80)?;
    ops::i64_store(vm, 0, l84, 32u32, l81)?;
    ops::i32_store(vm, 0, l84, 40u32, l83)?;
    l85 = l84;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
    }

    #[inline(never)]
    pub fn f_0de5a761a9bb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0de5a761a9bb_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b2f15e3d56af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l3, 40u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l6)?;
            ops::i32_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store(vm, 0, l10, 12u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 24u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 28u32)?;
    l14 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 32u32)?;
    l15 = s_i64_0;
    s_i32_2 = ops::i32_load(vm, 0, l3, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l15, s_i32_2, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l17)?;
            ops::i32_store(vm, 0, l23, 4u32, l19)?;
            ops::i32_store(vm, 0, l23, 8u32, l21)?;
            ops::i32_store(vm, 0, l23, 12u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l25 = s_i32_0;
    l27 = l15;
    s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l29, 16u32, l28)?;
    l30 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    l34 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l37 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    l38 = l37;
    l39 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
    l42 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l27)?;
    ops::i32_store(vm, 0, l43, 8u32, l30)?;
    ops::i32_store(vm, 0, l43, 12u32, l32)?;
    ops::i32_store(vm, 0, l43, 16u32, l34)?;
    ops::i32_store(vm, 0, l43, 20u32, l36)?;
    ops::i32_store(vm, 0, l43, 24u32, l38)?;
    ops::i32_store8(vm, 0, l43, 28u32, l39)?;
    ops::i32_store(vm, 0, l43, 32u32, l40)?;
    ops::i32_store(vm, 0, l43, 36u32, l41)?;
    ops::i32_store(vm, 0, l43, 40u32, l42)?;
    l26 = l43;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 128i64, host)?;
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l45 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_3;
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, 0i64, 1i32, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    s_i32_0 = ops::i32_load(vm, 0, l46, 24u32)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store8(vm, 0, l53, 0u32, l47)?;
                    ops::i32_store(vm, 0, l53, 4u32, l49)?;
                    ops::i32_store(vm, 0, l53, 8u32, l51)?;
                    ops::i32_store(vm, 0, l53, 12u32, l52)?;
                    l54 = l53;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l54);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_6: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l46, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, s_i32_1, host)?;
                    l12 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 8u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    'blk_8: {
                        if l13 != 0 {
                            l55 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            l59 = l58;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l60, 16u32, 8386093285582599492i64)?;
                            ops::i64_store(vm, 0, l60, 24u32, 7161919814584705125i64)?;
                            ops::i64_store(vm, 0, l60, 32u32, 8386658473162842151i64)?;
                            ops::i32_store8(vm, 0, l60, 40u32, 105i32)?;
                            ops::i32_store8(vm, 0, l60, 41u32, 118i32)?;
                            ops::i32_store8(vm, 0, l60, 42u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l61 = s_i32_1;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l61, 16u32, 2334397804646326816i64)?;
                            ops::i64_store(vm, 0, l61, 24u32, 8386109743896421732i64)?;
                            ops::i32_store8(vm, 0, l61, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l61, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l61, 34u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l60, l61, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store8(vm, 0, l63, 0u32, l55)?;
                            ops::i32_store(vm, 0, l63, 4u32, l57)?;
                            ops::i32_store(vm, 0, l63, 8u32, l59)?;
                            ops::i32_store(vm, 0, l63, 12u32, l62)?;
                            l64 = l63;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l64);
                        } else {
                        }
                    }
                    l13 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l46, 12u32)?;
                    l14 = s_i32_0;
                } else {
                }
            }
            l65 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l46, 16u32)?;
            l66 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l67 = s_i32_0;
            vm.memory_copy(0, 0, l67, l65, 44i32, host)?;
            ops::i64_store(vm, 0, l67, 0u32, l66)?;
            l26 = l67;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_9: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    'blk_10: {
                        if l13 != 0 {
                            l68 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                            l72 = l71;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l73, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l73, 24u32, 2838222416754911008i64)?;
                            ops::i64_store(vm, 0, l73, 32u32, 7598807758643225632i64)?;
                            ops::i32_store8(vm, 0, l73, 40u32, 118i32)?;
                            ops::i32_store8(vm, 0, l73, 41u32, 101i32)?;
                            ops::i32_store8(vm, 0, l73, 42u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 42i32, host)?;
                            l74 = s_i32_1;
                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                            ops::i32_store(vm, 0, l74, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l74, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l74, 16u32, 8583938196044280929i64)?;
                            ops::i64_store(vm, 0, l74, 24u32, 7214894650776646761i64)?;
                            ops::i64_store(vm, 0, l74, 32u32, 7598805615169528677i64)?;
                            ops::i32_store8(vm, 0, l74, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l74, 41u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l73, l74, host)?;
                            l75 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store8(vm, 0, l76, 0u32, l68)?;
                            ops::i32_store(vm, 0, l76, 4u32, l70)?;
                            ops::i32_store(vm, 0, l76, 8u32, l72)?;
                            ops::i32_store(vm, 0, l76, 12u32, l75)?;
                            l77 = l76;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l77);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l44, l12, host)?;
                    break 'blk_3;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
            l78 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l78, 32u32)?;
            'blk_11: {
                if ops::i64_ne(s_i64_0, 1i64) != 0 {
                    l79 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 42i32, host)?;
                    l85 = s_i32_1;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l85, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l85, 24u32, 7954874742192759909i64)?;
                    ops::i64_store(vm, 0, l85, 32u32, 6998715245723410804i64)?;
                    ops::i32_store8(vm, 0, l85, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l85, 41u32, 32i32)?;
                    l86 = l85;
                    s_i64_1 = ops::i64_load(vm, 0, l78, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l78, 32u32)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, s_i64_1, s_i64_2, host)?;
                    l87 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l88 = s_i32_1;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l88, 16u32, 8101821937370490400i64)?;
                    ops::i64_store(vm, 0, l88, 24u32, 7214885786081389613i64)?;
                    ops::i32_store8(vm, 0, l88, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l88, 33u32, 99i32)?;
                    ops::i32_store8(vm, 0, l88, 34u32, 108i32)?;
                    ops::i32_store8(vm, 0, l88, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l88, 36u32, 114i32)?;
                    ops::i32_store8(vm, 0, l88, 37u32, 97i32)?;
                    ops::i32_store8(vm, 0, l88, 38u32, 116i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l89 = s_i32_2;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l89, 16u32, 8104338752470413161i64)?;
                    ops::i64_store(vm, 0, l89, 24u32, 8026294576475300709i64)?;
                    ops::i32_store8(vm, 0, l89, 32u32, 108i32)?;
                    ops::i32_store8(vm, 0, l89, 33u32, 117i32)?;
                    ops::i32_store8(vm, 0, l89, 34u32, 109i32)?;
                    ops::i32_store8(vm, 0, l89, 35u32, 110i32)?;
                    ops::i32_store8(vm, 0, l89, 36u32, 32i32)?;
                    ops::i32_store8(vm, 0, l89, 37u32, 49i32)?;
                    ops::i32_store8(vm, 0, l89, 38u32, 41i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l88, l89, host)?;
                    l90 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l91 = s_i32_1;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l91, 16u32, l86)?;
                    ops::i32_store(vm, 0, l91, 20u32, l87)?;
                    ops::i32_store(vm, 0, l91, 24u32, l90)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l84, l91, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l79)?;
                    ops::i32_store(vm, 0, l93, 4u32, l81)?;
                    ops::i32_store(vm, 0, l93, 8u32, l83)?;
                    ops::i32_store(vm, 0, l93, 12u32, l92)?;
                    l94 = l93;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l94);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l0, l26, l12, l13, l14, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l96 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    l98 = l97;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    l100 = l99;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 12u32)?;
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store8(vm, 0, l102, 0u32, l96)?;
                    ops::i32_store(vm, 0, l102, 4u32, l98)?;
                    ops::i32_store(vm, 0, l102, 8u32, l100)?;
                    ops::i32_store(vm, 0, l102, 12u32, l101)?;
                    l103 = l102;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l103);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l44, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l78, 24u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l45, s_i64_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l12 = l104;
            l13 = 0i32;
            l14 = l2;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l105 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l106 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l107 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l44, host)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l106, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1), host)?;
    s_i32_1 = ops::i32_load(vm, 0, l107, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l108, 4u32)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_2), 4i64, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_1), s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, s_i64_0, s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l109 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l109, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l109, l105, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l109, l106, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l109, l107, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l109, l108, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l109, s_i32_1, host)?;
    l110 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l109, host)?;
    l111 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l45, host)?;
    l112 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store8(vm, 0, l115, 0u32, l110)?;
    ops::i32_store(vm, 0, l115, 4u32, l111)?;
    ops::i32_store(vm, 0, l115, 8u32, l112)?;
    ops::i32_store(vm, 0, l115, 12u32, l114)?;
    l116 = l115;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l116);
    }

    #[inline(never)]
    pub fn f_746eed14d69d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l6 = s_i32_0;
    ops::i32_store8(vm, 0, l6, 0u32, l3)?;
    ops::i32_store(vm, 0, l6, 4u32, l4)?;
    ops::i32_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_5a14d6c2a972_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l5)?;
            ops::i32_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l11;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_5a14d6c2a972(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5a14d6c2a972_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_598ff0b32e75(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    l9 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l12 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l13 = s_i32_0;
    ops::i32_store8(vm, 0, l13, 0u32, l9)?;
    ops::i32_store(vm, 0, l13, 4u32, l10)?;
    ops::i32_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_af293c91fa43(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l2)?;
    ops::i32_store(vm, 0, l5, 4u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_d41f87d26df3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l3)?;
    ops::i32_store(vm, 0, l7, 4u32, l6)?;
    l8 = l7;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_19e62a5f687f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 0i32;
    l5 = 2i32;
    l6 = 0i32;
    l7 = 0i32;
    l8 = 0i32;
    l9 = 0i64;
    l10 = 0i64;
    l11 = 0i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    l15 = 0i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    l19 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l22 = s_i32_0;
    ops::i32_store8(vm, 0, l22, 0u32, l19)?;
    ops::i32_store(vm, 0, l22, 4u32, l21)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l5)?;
    ops::i32_store8(vm, 0, l24, 4u32, l6)?;
    ops::i32_store(vm, 0, l24, 8u32, l7)?;
    ops::i32_store(vm, 0, l24, 12u32, l8)?;
    ops::i64_store(vm, 0, l24, 16u32, l9)?;
    ops::i64_store(vm, 0, l24, 24u32, l10)?;
    ops::i32_store(vm, 0, l24, 32u32, l14)?;
    ops::i32_store(vm, 0, l24, 36u32, l18)?;
    ops::i32_store(vm, 0, l24, 40u32, l23)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l31 = l30;
    l32 = 0i32;
    l33 = 0i64;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l32)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    l40 = l39;
    l41 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    l43 = l42;
    l44 = 0i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l48 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l48, 0u32, l41)?;
    ops::i32_store(vm, 0, l48, 4u32, l43)?;
    ops::i32_store(vm, 0, l48, 8u32, l47)?;
    l49 = l48;
    l50 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    l52 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    l54 = l53;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    l60 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    l62 = l61;
    l63 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 64i32, host)?;
    l64 = s_i32_0;
    ops::i32_store8(vm, 0, l64, 0u32, l3)?;
    ops::i32_store8(vm, 0, l64, 1u32, l4)?;
    ops::i32_store(vm, 0, l64, 4u32, l25)?;
    ops::i32_store(vm, 0, l64, 8u32, l27)?;
    ops::i32_store(vm, 0, l64, 12u32, l29)?;
    ops::i32_store(vm, 0, l64, 16u32, l31)?;
    ops::i32_store(vm, 0, l64, 20u32, l38)?;
    ops::i32_store(vm, 0, l64, 24u32, l40)?;
    ops::i32_store(vm, 0, l64, 28u32, l49)?;
    ops::i32_store(vm, 0, l64, 32u32, l50)?;
    ops::i32_store(vm, 0, l64, 36u32, l52)?;
    ops::i32_store(vm, 0, l64, 40u32, l54)?;
    ops::i32_store(vm, 0, l64, 44u32, l56)?;
    ops::i32_store(vm, 0, l64, 48u32, l58)?;
    ops::i32_store(vm, 0, l64, 52u32, l60)?;
    ops::i32_store(vm, 0, l64, 56u32, l62)?;
    ops::i32_store(vm, 0, l64, 60u32, l63)?;
    l65 = l64;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_195036a38f8c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l2 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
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
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_5b32bc09b677(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_cf53f56be0fe_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l5 = s_i32_1;
    ops::i32_store8(vm, 0, l5, 0u32, l2)?;
    ops::i32_store(vm, 0, l5, 4u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = 48i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 40i64, host)?;
    l12 = s_i32_0;
    l13 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l14 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l17 = s_i32_1;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l17, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l18 = 0i32;
            l19 = 10i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 16u32, l19)?;
            l21 = l20;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l22 = s_i32_1;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l22, host)?;
            l23 = s_i32_0;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l24)?;
            ops::i32_store(vm, 0, l27, 4u32, l26)?;
            l28 = l27;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                } else {
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l29, host)?;
            l30 = s_i32_0;
            l31 = 0i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                } else {
                    s_i32_0 = l34;
                }
            }
            l35 = s_i32_0;
            l36 = 48i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l38, l35, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l12, s_i32_1, host)?;
            l39 = 0i32;
            l40 = 10i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l41 = s_i32_1;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 16u32, l40)?;
            l42 = l41;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l43 = s_i32_1;
            ops::i32_store8(vm, 0, l43, 0u32, l39)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l13, l43, host)?;
            l44 = s_i32_0;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l45)?;
            ops::i32_store(vm, 0, l48, 4u32, l47)?;
            l49 = l48;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                } else {
                    s_i32_0 = l49;
                }
            }
            l13 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l12, host)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    l52 = ops::i64_extend_i32_u(s_i32_0);
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l52, 0i64)) != 0 {
                break 'blk_7;
            }
            l52 = ops::i64_sub(l52, 1i64);
            l53 = l50;
            l54 = l52;
            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
            'blk_9: {
                if ops::i64_lt_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l55 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l53, l54, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                    s_i32_0 = l57;
                } else {
                    l58 = 0i32;
                    l59 = 0i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l58)?;
                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                    s_i32_0 = l63;
                }
            }
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    l65 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l51, l65, host)?;
                } else {
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l51, host)?;
    l66 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l66;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 13usize, __t0);
    }

    #[inline(never)]
    pub fn f_cf53f56be0fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cf53f56be0fe_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_58e6d71ffdcb_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l5 = s_i32_1;
    ops::i32_store8(vm, 0, l5, 0u32, l2)?;
    ops::i32_store(vm, 0, l5, 4u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = 45i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 16u32, l11)?;
            ops::i32_store(vm, 0, l13, 20u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l14;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
            l15 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t1 = l15;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_58e6d71ffdcb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_58e6d71ffdcb_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7eb62f02c45c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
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
    let mut l100: i32 = 0i32;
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
    let mut l114: i32 = 0i32;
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
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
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
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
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
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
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
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i64 = 0i64;
    let mut l227: i64 = 0i64;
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
    let mut l248: i64 = 0i64;
    let mut l249: i64 = 0i64;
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
    let mut l266: i64 = 0i64;
    let mut l267: i64 = 0i64;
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
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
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
    let mut l306: i64 = 0i64;
    let mut l307: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l5)?;
            ops::i32_store(vm, 0, l21, 4u32, l7)?;
            ops::i32_store(vm, 0, l21, 8u32, l11)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = 0i64;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l30)?;
            ops::i32_store(vm, 0, l33, 4u32, l32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l34)?;
            ops::i32_store(vm, 0, l37, 4u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l23)?;
            ops::i32_store(vm, 0, l39, 4u32, l25)?;
            ops::i32_store(vm, 0, l39, 8u32, l29)?;
            ops::i32_store(vm, 0, l39, 12u32, l38)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, l4)?;
            ops::i32_store(vm, 0, l41, 4u32, l22)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l42;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l43 = s_i32_0;
                    l44 = 2i32;
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    l48 = 0i64;
                    l49 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i64_store(vm, 0, l50, 0u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    l52 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store8(vm, 0, l55, 0u32, l52)?;
                    ops::i32_store(vm, 0, l55, 4u32, l54)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, l56)?;
                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l45)?;
                    ops::i32_store(vm, 0, l61, 4u32, l47)?;
                    ops::i32_store(vm, 0, l61, 8u32, l51)?;
                    ops::i32_store(vm, 0, l61, 12u32, l60)?;
                    l62 = l61;
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    l66 = 0i64;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    l70 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l70)?;
                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l74)?;
                    ops::i32_store(vm, 0, l77, 4u32, l76)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, l63)?;
                    ops::i32_store(vm, 0, l79, 4u32, l65)?;
                    ops::i32_store(vm, 0, l79, 8u32, l69)?;
                    ops::i32_store(vm, 0, l79, 12u32, l78)?;
                    l80 = l79;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, l44)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l81, 4u32, l62)?;
                    ops::i32_store(vm, 0, l81, 8u32, l80)?;
                    l82 = l81;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t1 = l82;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
                            l83 = s_i32_0;
                            l84 = 3i32;
                            l85 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                            l87 = l86;
                            l88 = 0i64;
                            l89 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i64_store(vm, 0, l90, 0u32, l88)?;
                            ops::i64_store(vm, 0, l90, 8u32, l89)?;
                            l91 = l90;
                            l92 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l93 = s_i32_0;
                            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                            l94 = l93;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l95 = s_i32_0;
                            ops::i32_store8(vm, 0, l95, 0u32, l92)?;
                            ops::i32_store(vm, 0, l95, 4u32, l94)?;
                            l96 = l95;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l97 = s_i32_0;
                            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                            l98 = l97;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l99 = s_i32_0;
                            ops::i32_store(vm, 0, l99, 0u32, l96)?;
                            ops::i32_store(vm, 0, l99, 4u32, l98)?;
                            l100 = l99;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l101 = s_i32_0;
                            ops::i32_store(vm, 0, l101, 0u32, l85)?;
                            ops::i32_store(vm, 0, l101, 4u32, l87)?;
                            ops::i32_store(vm, 0, l101, 8u32, l91)?;
                            ops::i32_store(vm, 0, l101, 12u32, l100)?;
                            l102 = l101;
                            l103 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            l105 = l104;
                            l106 = 0i64;
                            l107 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i64_store(vm, 0, l108, 0u32, l106)?;
                            ops::i64_store(vm, 0, l108, 8u32, l107)?;
                            l109 = l108;
                            l110 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                            l112 = l111;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store8(vm, 0, l113, 0u32, l110)?;
                            ops::i32_store(vm, 0, l113, 4u32, l112)?;
                            l114 = l113;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l115 = s_i32_0;
                            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                            l116 = l115;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, l114)?;
                            ops::i32_store(vm, 0, l117, 4u32, l116)?;
                            l118 = l117;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, l103)?;
                            ops::i32_store(vm, 0, l119, 4u32, l105)?;
                            ops::i32_store(vm, 0, l119, 8u32, l109)?;
                            ops::i32_store(vm, 0, l119, 12u32, l118)?;
                            l120 = l119;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, l84)?;
                            ops::i32_store(vm, 0, l121, 4u32, l102)?;
                            ops::i32_store(vm, 0, l121, 8u32, l120)?;
                            l122 = l121;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t2 = l122;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 3i32) != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l2, 16u32)?;
                                    l123 = s_i64_0;
                                    l124 = 4i32;
                                    l125 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l126 = s_i32_0;
                                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                                    l127 = l126;
                                    l128 = 0i64;
                                    l129 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l130 = s_i32_0;
                                    ops::i64_store(vm, 0, l130, 0u32, l128)?;
                                    ops::i64_store(vm, 0, l130, 8u32, l129)?;
                                    l131 = l130;
                                    l132 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l133 = s_i32_0;
                                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                    l134 = l133;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l135 = s_i32_0;
                                    ops::i32_store8(vm, 0, l135, 0u32, l132)?;
                                    ops::i32_store(vm, 0, l135, 4u32, l134)?;
                                    l136 = l135;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l137 = s_i32_0;
                                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                    l138 = l137;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l139 = s_i32_0;
                                    ops::i32_store(vm, 0, l139, 0u32, l136)?;
                                    ops::i32_store(vm, 0, l139, 4u32, l138)?;
                                    l140 = l139;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l141 = s_i32_0;
                                    ops::i32_store(vm, 0, l141, 0u32, l125)?;
                                    ops::i32_store(vm, 0, l141, 4u32, l127)?;
                                    ops::i32_store(vm, 0, l141, 8u32, l131)?;
                                    ops::i32_store(vm, 0, l141, 12u32, l140)?;
                                    l142 = l141;
                                    l143 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l144 = s_i32_0;
                                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                                    ops::i32_store(vm, 0, l144, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l144, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                                    l145 = l144;
                                    l146 = 0i64;
                                    l147 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l148 = s_i32_0;
                                    ops::i64_store(vm, 0, l148, 0u32, l146)?;
                                    ops::i64_store(vm, 0, l148, 8u32, l147)?;
                                    l149 = l148;
                                    l150 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l151 = s_i32_0;
                                    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                                    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                                    l152 = l151;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l153 = s_i32_0;
                                    ops::i32_store8(vm, 0, l153, 0u32, l150)?;
                                    ops::i32_store(vm, 0, l153, 4u32, l152)?;
                                    l154 = l153;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l155 = s_i32_0;
                                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                                    l156 = l155;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l157 = s_i32_0;
                                    ops::i32_store(vm, 0, l157, 0u32, l154)?;
                                    ops::i32_store(vm, 0, l157, 4u32, l156)?;
                                    l158 = l157;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l159 = s_i32_0;
                                    ops::i32_store(vm, 0, l159, 0u32, l143)?;
                                    ops::i32_store(vm, 0, l159, 4u32, l145)?;
                                    ops::i32_store(vm, 0, l159, 8u32, l149)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l159, 12u32, l158)?;
                                    l160 = l159;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l161 = s_i32_0;
                                    ops::i32_store(vm, 0, l161, 0u32, l124)?;
                                    ops::i32_store(vm, 0, l161, 4u32, l142)?;
                                    ops::i32_store(vm, 0, l161, 8u32, l160)?;
                                    l162 = l161;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t3 = l162;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    'blk_5: {
                                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                            s_i64_0 = ops::i64_load(vm, 0, l2, 24u32)?;
                                            l163 = s_i64_0;
                                            l164 = 5i32;
                                            l165 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l166 = s_i32_0;
                                            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                                            ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                                            l167 = l166;
                                            l168 = 0i64;
                                            l169 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l170 = s_i32_0;
                                            ops::i64_store(vm, 0, l170, 0u32, l168)?;
                                            ops::i64_store(vm, 0, l170, 8u32, l169)?;
                                            l171 = l170;
                                            l172 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l173 = s_i32_0;
                                            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                                            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                                            l174 = l173;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l175 = s_i32_0;
                                            ops::i32_store8(vm, 0, l175, 0u32, l172)?;
                                            ops::i32_store(vm, 0, l175, 4u32, l174)?;
                                            l176 = l175;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l177 = s_i32_0;
                                            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                                            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                                            l178 = l177;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l179 = s_i32_0;
                                            ops::i32_store(vm, 0, l179, 0u32, l176)?;
                                            ops::i32_store(vm, 0, l179, 4u32, l178)?;
                                            l180 = l179;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l181 = s_i32_0;
                                            ops::i32_store(vm, 0, l181, 0u32, l165)?;
                                            ops::i32_store(vm, 0, l181, 4u32, l167)?;
                                            ops::i32_store(vm, 0, l181, 8u32, l171)?;
                                            ops::i32_store(vm, 0, l181, 12u32, l180)?;
                                            l182 = l181;
                                            l183 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l184 = s_i32_0;
                                            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                            l185 = l184;
                                            l186 = 0i64;
                                            l187 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l188 = s_i32_0;
                                            ops::i64_store(vm, 0, l188, 0u32, l186)?;
                                            ops::i64_store(vm, 0, l188, 8u32, l187)?;
                                            l189 = l188;
                                            l190 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l191 = s_i32_0;
                                            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                            ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                            l192 = l191;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l193 = s_i32_0;
                                            ops::i32_store8(vm, 0, l193, 0u32, l190)?;
                                            ops::i32_store(vm, 0, l193, 4u32, l192)?;
                                            l194 = l193;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l195 = s_i32_0;
                                            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                                            ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                                            l196 = l195;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l197 = s_i32_0;
                                            ops::i32_store(vm, 0, l197, 0u32, l194)?;
                                            ops::i32_store(vm, 0, l197, 4u32, l196)?;
                                            l198 = l197;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l199 = s_i32_0;
                                            ops::i32_store(vm, 0, l199, 0u32, l183)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l199, 4u32, l185)?;
                                            ops::i32_store(vm, 0, l199, 8u32, l189)?;
                                            ops::i32_store(vm, 0, l199, 12u32, l198)?;
                                            l200 = l199;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                            l201 = s_i32_0;
                                            ops::i32_store(vm, 0, l201, 0u32, l164)?;
                                            ops::i32_store(vm, 0, l201, 4u32, l182)?;
                                            ops::i32_store(vm, 0, l201, 8u32, l200)?;
                                            l202 = l201;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            let __t4 = l202;
                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l2, 32u32)?;
                                                    l203 = s_i32_0;
                                                    l204 = 6i32;
                                                    l205 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l206 = s_i32_0;
                                                    ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                                                    ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                                                    l207 = l206;
                                                    l208 = 0i64;
                                                    l209 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l210 = s_i32_0;
                                                    ops::i64_store(vm, 0, l210, 0u32, l208)?;
                                                    ops::i64_store(vm, 0, l210, 8u32, l209)?;
                                                    l211 = l210;
                                                    l212 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l213 = s_i32_0;
                                                    ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
                                                    ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
                                                    l214 = l213;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l215 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l215, 0u32, l212)?;
                                                    ops::i32_store(vm, 0, l215, 4u32, l214)?;
                                                    l216 = l215;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l217 = s_i32_0;
                                                    ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
                                                    ops::i32_store(vm, 0, l217, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l217, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
                                                    l218 = l217;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l219 = s_i32_0;
                                                    ops::i32_store(vm, 0, l219, 0u32, l216)?;
                                                    ops::i32_store(vm, 0, l219, 4u32, l218)?;
                                                    l220 = l219;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l221 = s_i32_0;
                                                    ops::i32_store(vm, 0, l221, 0u32, l205)?;
                                                    ops::i32_store(vm, 0, l221, 4u32, l207)?;
                                                    ops::i32_store(vm, 0, l221, 8u32, l211)?;
                                                    ops::i32_store(vm, 0, l221, 12u32, l220)?;
                                                    l222 = l221;
                                                    l223 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l224 = s_i32_0;
                                                    ops::i32_store(vm, 0, l224, 0u32, ops::i32_add(l224, 16i32))?;
                                                    ops::i32_store(vm, 0, l224, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l224, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l224, 12u32, 1i32)?;
                                                    l225 = l224;
                                                    l226 = 0i64;
                                                    l227 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l228 = s_i32_0;
                                                    ops::i64_store(vm, 0, l228, 0u32, l226)?;
                                                    ops::i64_store(vm, 0, l228, 8u32, l227)?;
                                                    l229 = l228;
                                                    l230 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l231 = s_i32_0;
                                                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                                                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                                                    l232 = l231;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l233 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l233, 0u32, l230)?;
                                                    ops::i32_store(vm, 0, l233, 4u32, l232)?;
                                                    l234 = l233;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l235 = s_i32_0;
                                                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                                                    ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                                                    l236 = l235;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l237 = s_i32_0;
                                                    ops::i32_store(vm, 0, l237, 0u32, l234)?;
                                                    ops::i32_store(vm, 0, l237, 4u32, l236)?;
                                                    l238 = l237;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l239 = s_i32_0;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l239, 0u32, l223)?;
                                                    ops::i32_store(vm, 0, l239, 4u32, l225)?;
                                                    ops::i32_store(vm, 0, l239, 8u32, l229)?;
                                                    ops::i32_store(vm, 0, l239, 12u32, l238)?;
                                                    l240 = l239;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                    l241 = s_i32_0;
                                                    ops::i32_store(vm, 0, l241, 0u32, l204)?;
                                                    ops::i32_store(vm, 0, l241, 4u32, l222)?;
                                                    ops::i32_store(vm, 0, l241, 8u32, l240)?;
                                                    l242 = l241;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    let __t5 = l242;
                                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                                    'blk_7: {
                                                        if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l2, 36u32)?;
                                                            l243 = s_i32_0;
                                                            l244 = 7i32;
                                                            l245 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l246 = s_i32_0;
                                                            ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
                                                            ops::i32_store(vm, 0, l246, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l246, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
                                                            l247 = l246;
                                                            l248 = 0i64;
                                                            l249 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l250 = s_i32_0;
                                                            ops::i64_store(vm, 0, l250, 0u32, l248)?;
                                                            ops::i64_store(vm, 0, l250, 8u32, l249)?;
                                                            l251 = l250;
                                                            l252 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l253 = s_i32_0;
                                                            ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                                                            ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                                                            l254 = l253;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l255 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l255, 0u32, l252)?;
                                                            ops::i32_store(vm, 0, l255, 4u32, l254)?;
                                                            l256 = l255;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l257 = s_i32_0;
                                                            ops::i32_store(vm, 0, l257, 0u32, ops::i32_add(l257, 16i32))?;
                                                            ops::i32_store(vm, 0, l257, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l257, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l257, 12u32, 1i32)?;
                                                            l258 = l257;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l259 = s_i32_0;
                                                            ops::i32_store(vm, 0, l259, 0u32, l256)?;
                                                            ops::i32_store(vm, 0, l259, 4u32, l258)?;
                                                            l260 = l259;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l261 = s_i32_0;
                                                            ops::i32_store(vm, 0, l261, 0u32, l245)?;
                                                            ops::i32_store(vm, 0, l261, 4u32, l247)?;
                                                            ops::i32_store(vm, 0, l261, 8u32, l251)?;
                                                            ops::i32_store(vm, 0, l261, 12u32, l260)?;
                                                            l262 = l261;
                                                            l263 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l264 = s_i32_0;
                                                            ops::i32_store(vm, 0, l264, 0u32, ops::i32_add(l264, 16i32))?;
                                                            ops::i32_store(vm, 0, l264, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l264, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l264, 12u32, 1i32)?;
                                                            l265 = l264;
                                                            l266 = 0i64;
                                                            l267 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l268 = s_i32_0;
                                                            ops::i64_store(vm, 0, l268, 0u32, l266)?;
                                                            ops::i64_store(vm, 0, l268, 8u32, l267)?;
                                                            l269 = l268;
                                                            l270 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l271 = s_i32_0;
                                                            ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                                                            ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                                                            l272 = l271;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l273 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l273, 0u32, l270)?;
                                                            ops::i32_store(vm, 0, l273, 4u32, l272)?;
                                                            l274 = l273;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l275 = s_i32_0;
                                                            ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
                                                            ops::i32_store(vm, 0, l275, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l275, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
                                                            l276 = l275;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l277 = s_i32_0;
                                                            ops::i32_store(vm, 0, l277, 0u32, l274)?;
                                                            ops::i32_store(vm, 0, l277, 4u32, l276)?;
                                                            vm.deduct_1(host)?;
                                                            l278 = l277;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l279 = s_i32_0;
                                                            ops::i32_store(vm, 0, l279, 0u32, l263)?;
                                                            ops::i32_store(vm, 0, l279, 4u32, l265)?;
                                                            ops::i32_store(vm, 0, l279, 8u32, l269)?;
                                                            ops::i32_store(vm, 0, l279, 12u32, l278)?;
                                                            l280 = l279;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l281 = s_i32_0;
                                                            ops::i32_store(vm, 0, l281, 0u32, l244)?;
                                                            ops::i32_store(vm, 0, l281, 4u32, l262)?;
                                                            ops::i32_store(vm, 0, l281, 8u32, l280)?;
                                                            l282 = l281;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            let __t6 = l282;
                                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l2, 40u32)?;
                                                            l283 = s_i32_0;
                                                            l284 = 8i32;
                                                            l285 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l286 = s_i32_0;
                                                            ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                                                            ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                                                            l287 = l286;
                                                            l288 = 0i64;
                                                            l289 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l290 = s_i32_0;
                                                            ops::i64_store(vm, 0, l290, 0u32, l288)?;
                                                            ops::i64_store(vm, 0, l290, 8u32, l289)?;
                                                            l291 = l290;
                                                            l292 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l293 = s_i32_0;
                                                            ops::i32_store(vm, 0, l293, 0u32, ops::i32_add(l293, 16i32))?;
                                                            ops::i32_store(vm, 0, l293, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l293, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l293, 12u32, 1i32)?;
                                                            l294 = l293;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l295 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l295, 0u32, l292)?;
                                                            ops::i32_store(vm, 0, l295, 4u32, l294)?;
                                                            l296 = l295;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l297 = s_i32_0;
                                                            ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                                                            ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                                                            l298 = l297;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l299 = s_i32_0;
                                                            ops::i32_store(vm, 0, l299, 0u32, l296)?;
                                                            ops::i32_store(vm, 0, l299, 4u32, l298)?;
                                                            l300 = l299;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l301 = s_i32_0;
                                                            ops::i32_store(vm, 0, l301, 0u32, l285)?;
                                                            ops::i32_store(vm, 0, l301, 4u32, l287)?;
                                                            ops::i32_store(vm, 0, l301, 8u32, l291)?;
                                                            ops::i32_store(vm, 0, l301, 12u32, l300)?;
                                                            l302 = l301;
                                                            l303 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l304 = s_i32_0;
                                                            ops::i32_store(vm, 0, l304, 0u32, ops::i32_add(l304, 16i32))?;
                                                            ops::i32_store(vm, 0, l304, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l304, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l304, 12u32, 1i32)?;
                                                            l305 = l304;
                                                            l306 = 0i64;
                                                            l307 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l308 = s_i32_0;
                                                            ops::i64_store(vm, 0, l308, 0u32, l306)?;
                                                            ops::i64_store(vm, 0, l308, 8u32, l307)?;
                                                            l309 = l308;
                                                            l310 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l311 = s_i32_0;
                                                            ops::i32_store(vm, 0, l311, 0u32, ops::i32_add(l311, 16i32))?;
                                                            ops::i32_store(vm, 0, l311, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l311, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l311, 12u32, 1i32)?;
                                                            l312 = l311;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l313 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l313, 0u32, l310)?;
                                                            ops::i32_store(vm, 0, l313, 4u32, l312)?;
                                                            l314 = l313;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l315 = s_i32_0;
                                                            ops::i32_store(vm, 0, l315, 0u32, ops::i32_add(l315, 16i32))?;
                                                            ops::i32_store(vm, 0, l315, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l315, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l315, 12u32, 1i32)?;
                                                            l316 = l315;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l317 = s_i32_0;
                                                            ops::i32_store(vm, 0, l317, 0u32, l314)?;
                                                            ops::i32_store(vm, 0, l317, 4u32, l316)?;
                                                            vm.deduct_1(host)?;
                                                            l318 = l317;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l319 = s_i32_0;
                                                            ops::i32_store(vm, 0, l319, 0u32, l303)?;
                                                            ops::i32_store(vm, 0, l319, 4u32, l305)?;
                                                            ops::i32_store(vm, 0, l319, 8u32, l309)?;
                                                            ops::i32_store(vm, 0, l319, 12u32, l318)?;
                                                            l320 = l319;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l321 = s_i32_0;
                                                            ops::i32_store(vm, 0, l321, 0u32, l284)?;
                                                            ops::i32_store(vm, 0, l321, 4u32, l302)?;
                                                            ops::i32_store(vm, 0, l321, 8u32, l320)?;
                                                            l322 = l321;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            let __t7 = l322;
                                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t7);
                                                        }
                                                    }
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_7eb62f02c45c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7eb62f02c45c_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_acb37fb272c4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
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
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = 117i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 56i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            l12 = 58i64;
            l13 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 16u32, l7)?;
            ops::i32_store(vm, 0, l16, 20u32, l11)?;
            ops::i32_store(vm, 0, l16, 24u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 16u32, l17)?;
            ops::i32_store(vm, 0, l19, 20u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l20;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l21 = s_i32_0;
                    l22 = 105i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    l26 = 51i64;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    l30 = 50i64;
                    l31 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    l34 = 58i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 16u32, l25)?;
                    ops::i32_store(vm, 0, l38, 20u32, l29)?;
                    ops::i32_store(vm, 0, l38, 24u32, l33)?;
                    ops::i32_store(vm, 0, l38, 28u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l21, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l41, 16u32, l39)?;
                    ops::i32_store(vm, 0, l41, 20u32, l40)?;
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t1 = l42;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
                            l43 = s_i32_0;
                            l44 = 117i64;
                            l45 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i64_store(vm, 0, l46, 0u32, l44)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            l47 = l46;
                            l48 = 51i64;
                            l49 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            l52 = 50i64;
                            l53 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l54 = s_i32_0;
                            ops::i64_store(vm, 0, l54, 0u32, l52)?;
                            ops::i64_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            l56 = 58i64;
                            l57 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i64_store(vm, 0, l58, 0u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l60, 16u32, l47)?;
                            ops::i32_store(vm, 0, l60, 20u32, l51)?;
                            ops::i32_store(vm, 0, l60, 24u32, l55)?;
                            ops::i32_store(vm, 0, l60, 28u32, l59)?;
                            l61 = l60;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l43, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l63, 16u32, l61)?;
                            ops::i32_store(vm, 0, l63, 20u32, l62)?;
                            l64 = l63;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t2 = l64;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t2);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 3i32) != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l2, 16u32)?;
                                    l65 = s_i64_0;
                                    l66 = 105i64;
                                    l67 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                                    l69 = l68;
                                    l70 = 54i64;
                                    l71 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                    l73 = l72;
                                    l74 = 52i64;
                                    l75 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i64_store(vm, 0, l76, 0u32, l74)?;
                                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                    l77 = l76;
                                    l78 = 58i64;
                                    l79 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i64_store(vm, 0, l80, 0u32, l78)?;
                                    ops::i64_store(vm, 0, l80, 8u32, l79)?;
                                    l81 = l80;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 4i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 4i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l82, 16u32, l69)?;
                                    ops::i32_store(vm, 0, l82, 20u32, l73)?;
                                    ops::i32_store(vm, 0, l82, 24u32, l77)?;
                                    ops::i32_store(vm, 0, l82, 28u32, l81)?;
                                    l83 = l82;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l65, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l84 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                    ops::i32_store(vm, 0, l85, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l85, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l85, 16u32, l83)?;
                                    ops::i32_store(vm, 0, l85, 20u32, l84)?;
                                    l86 = l85;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t3 = l86;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t3);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    'blk_5: {
                                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                            s_i64_0 = ops::i64_load(vm, 0, l2, 24u32)?;
                                            l87 = s_i64_0;
                                            l88 = 117i64;
                                            l89 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l90 = s_i32_0;
                                            ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                            ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                            l91 = l90;
                                            l92 = 54i64;
                                            l93 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l94 = s_i32_0;
                                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                            l95 = l94;
                                            l96 = 52i64;
                                            l97 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l98 = s_i32_0;
                                            ops::i64_store(vm, 0, l98, 0u32, l96)?;
                                            ops::i64_store(vm, 0, l98, 8u32, l97)?;
                                            l99 = l98;
                                            l100 = 58i64;
                                            l101 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l102 = s_i32_0;
                                            ops::i64_store(vm, 0, l102, 0u32, l100)?;
                                            ops::i64_store(vm, 0, l102, 8u32, l101)?;
                                            l103 = l102;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                            l104 = s_i32_0;
                                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                            ops::i32_store(vm, 0, l104, 4u32, 4i32)?;
                                            ops::i32_store(vm, 0, l104, 8u32, 4i32)?;
                                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l104, 16u32, l91)?;
                                            ops::i32_store(vm, 0, l104, 20u32, l95)?;
                                            ops::i32_store(vm, 0, l104, 24u32, l99)?;
                                            ops::i32_store(vm, 0, l104, 28u32, l103)?;
                                            l105 = l104;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l87, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            l106 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                            l107 = s_i32_0;
                                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                            ops::i32_store(vm, 0, l107, 4u32, 2i32)?;
                                            ops::i32_store(vm, 0, l107, 8u32, 2i32)?;
                                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l107, 16u32, l105)?;
                                            ops::i32_store(vm, 0, l107, 20u32, l106)?;
                                            l108 = l107;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            let __t4 = l108;
                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t4);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l2, 32u32)?;
                                                    l109 = s_i32_0;
                                                    l110 = 105i64;
                                                    l111 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l112 = s_i32_0;
                                                    ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                                    ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                                    l113 = l112;
                                                    l114 = 49i64;
                                                    l115 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l116 = s_i32_0;
                                                    ops::i64_store(vm, 0, l116, 0u32, l114)?;
                                                    ops::i64_store(vm, 0, l116, 8u32, l115)?;
                                                    l117 = l116;
                                                    l118 = 50i64;
                                                    l119 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l120 = s_i32_0;
                                                    ops::i64_store(vm, 0, l120, 0u32, l118)?;
                                                    ops::i64_store(vm, 0, l120, 8u32, l119)?;
                                                    l121 = l120;
                                                    l122 = 56i64;
                                                    l123 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l124 = s_i32_0;
                                                    ops::i64_store(vm, 0, l124, 0u32, l122)?;
                                                    ops::i64_store(vm, 0, l124, 8u32, l123)?;
                                                    l125 = l124;
                                                    l126 = 58i64;
                                                    l127 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l128 = s_i32_0;
                                                    ops::i64_store(vm, 0, l128, 0u32, l126)?;
                                                    ops::i64_store(vm, 0, l128, 8u32, l127)?;
                                                    l129 = l128;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                                                    l130 = s_i32_0;
                                                    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                                    ops::i32_store(vm, 0, l130, 4u32, 5i32)?;
                                                    ops::i32_store(vm, 0, l130, 8u32, 5i32)?;
                                                    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l130, 16u32, l113)?;
                                                    ops::i32_store(vm, 0, l130, 20u32, l117)?;
                                                    ops::i32_store(vm, 0, l130, 24u32, l121)?;
                                                    ops::i32_store(vm, 0, l130, 28u32, l125)?;
                                                    ops::i32_store(vm, 0, l130, 32u32, l129)?;
                                                    l131 = l130;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l109, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                    l132 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                                    l133 = s_i32_0;
                                                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                                    ops::i32_store(vm, 0, l133, 4u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l133, 8u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l133, 16u32, l131)?;
                                                    ops::i32_store(vm, 0, l133, 20u32, l132)?;
                                                    l134 = l133;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    let __t5 = l134;
                                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t5);
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                                    'blk_7: {
                                                        if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l2, 36u32)?;
                                                            l135 = s_i32_0;
                                                            l136 = 117i64;
                                                            l137 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l138 = s_i32_0;
                                                            ops::i64_store(vm, 0, l138, 0u32, l136)?;
                                                            ops::i64_store(vm, 0, l138, 8u32, l137)?;
                                                            l139 = l138;
                                                            l140 = 49i64;
                                                            l141 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l142 = s_i32_0;
                                                            ops::i64_store(vm, 0, l142, 0u32, l140)?;
                                                            ops::i64_store(vm, 0, l142, 8u32, l141)?;
                                                            l143 = l142;
                                                            l144 = 50i64;
                                                            l145 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l146 = s_i32_0;
                                                            ops::i64_store(vm, 0, l146, 0u32, l144)?;
                                                            ops::i64_store(vm, 0, l146, 8u32, l145)?;
                                                            l147 = l146;
                                                            l148 = 56i64;
                                                            l149 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l150 = s_i32_0;
                                                            ops::i64_store(vm, 0, l150, 0u32, l148)?;
                                                            ops::i64_store(vm, 0, l150, 8u32, l149)?;
                                                            l151 = l150;
                                                            l152 = 58i64;
                                                            l153 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l154 = s_i32_0;
                                                            ops::i64_store(vm, 0, l154, 0u32, l152)?;
                                                            ops::i64_store(vm, 0, l154, 8u32, l153)?;
                                                            l155 = l154;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                                                            l156 = s_i32_0;
                                                            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                                            ops::i32_store(vm, 0, l156, 4u32, 5i32)?;
                                                            ops::i32_store(vm, 0, l156, 8u32, 5i32)?;
                                                            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l156, 16u32, l139)?;
                                                            ops::i32_store(vm, 0, l156, 20u32, l143)?;
                                                            ops::i32_store(vm, 0, l156, 24u32, l147)?;
                                                            ops::i32_store(vm, 0, l156, 28u32, l151)?;
                                                            ops::i32_store(vm, 0, l156, 32u32, l155)?;
                                                            l157 = l156;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l135, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                            l158 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                                            l159 = s_i32_0;
                                                            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                                                            ops::i32_store(vm, 0, l159, 4u32, 2i32)?;
                                                            ops::i32_store(vm, 0, l159, 8u32, 2i32)?;
                                                            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l159, 16u32, l157)?;
                                                            ops::i32_store(vm, 0, l159, 20u32, l158)?;
                                                            l160 = l159;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            let __t6 = l160;
                                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t6);
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l2, 40u32)?;
                                                            l161 = s_i32_0;
                                                            l162 = 105i64;
                                                            l163 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l164 = s_i32_0;
                                                            ops::i64_store(vm, 0, l164, 0u32, l162)?;
                                                            ops::i64_store(vm, 0, l164, 8u32, l163)?;
                                                            l165 = l164;
                                                            l166 = 110i64;
                                                            l167 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l168 = s_i32_0;
                                                            ops::i64_store(vm, 0, l168, 0u32, l166)?;
                                                            ops::i64_store(vm, 0, l168, 8u32, l167)?;
                                                            l169 = l168;
                                                            l170 = 116i64;
                                                            l171 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l172 = s_i32_0;
                                                            ops::i64_store(vm, 0, l172, 0u32, l170)?;
                                                            ops::i64_store(vm, 0, l172, 8u32, l171)?;
                                                            l173 = l172;
                                                            l174 = 58i64;
                                                            l175 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l176 = s_i32_0;
                                                            ops::i64_store(vm, 0, l176, 0u32, l174)?;
                                                            ops::i64_store(vm, 0, l176, 8u32, l175)?;
                                                            l177 = l176;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                                            l178 = s_i32_0;
                                                            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                                            ops::i32_store(vm, 0, l178, 4u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l178, 8u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l178, 16u32, l165)?;
                                                            ops::i32_store(vm, 0, l178, 20u32, l169)?;
                                                            ops::i32_store(vm, 0, l178, 24u32, l173)?;
                                                            ops::i32_store(vm, 0, l178, 28u32, l177)?;
                                                            l179 = l178;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l161, host)?;
                                                            l180 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                                            l181 = s_i32_0;
                                                            ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                                                            ops::i32_store(vm, 0, l181, 4u32, 2i32)?;
                                                            ops::i32_store(vm, 0, l181, 8u32, 2i32)?;
                                                            ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l181, 16u32, l179)?;
                                                            ops::i32_store(vm, 0, l181, 20u32, l180)?;
                                                            l182 = l181;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            let __t7 = l182;
                                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t7);
                                                        }
                                                    }
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_acb37fb272c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_acb37fb272c4_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_72c06f8ac53d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l4 = s_i32_0;
            l5 = 100i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 99i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = 47i64;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 16u32, l8)?;
            ops::i32_store(vm, 0, l17, 20u32, l12)?;
            ops::i32_store(vm, 0, l17, 24u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 16u32, l18)?;
            ops::i32_store(vm, 0, l20, 20u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l21;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l22 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
    }

    #[inline(never)]
    pub fn f_72c06f8ac53d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_72c06f8ac53d_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2ee516b91422_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l4 = s_i32_0;
                    l5 = 100i64;
                    l6 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l7 = s_i32_0;
                    ops::i64_store(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    l8 = l7;
                    l9 = 99i64;
                    l10 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    l12 = l11;
                    l13 = 47i64;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l17, 16u32, l8)?;
                    ops::i32_store(vm, 0, l17, 20u32, l12)?;
                    ops::i32_store(vm, 0, l17, 24u32, l16)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l20, 16u32, l18)?;
                    ops::i32_store(vm, 0, l20, 20u32, l19)?;
                    l21 = l20;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t0 = l21;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                }
            }
        }
    }
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
    }

    #[inline(never)]
    pub fn f_2ee516b91422(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2ee516b91422_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
