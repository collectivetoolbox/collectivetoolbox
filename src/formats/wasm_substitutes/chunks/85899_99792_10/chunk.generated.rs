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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_10`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_2290ff3ab7fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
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
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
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
    let mut l101: i64 = 0i64;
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
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = l4;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 8319108854100224288i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 2338340626399456873i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l11, 48u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l6)?;
            ops::i32_store8(vm, 0, l13, 4u32, l7)?;
            ops::i32_store(vm, 0, l13, 8u32, l9)?;
            ops::i64_store(vm, 0, l13, 16u32, l10)?;
            ops::i32_store(vm, 0, l13, 24u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, s_i32_3, host)?;
    l15 = 1114370i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = l4;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l19)?;
            ops::i32_store8(vm, 0, l25, 4u32, l20)?;
            ops::i32_store(vm, 0, l25, 8u32, l22)?;
            ops::i64_store(vm, 0, l25, 16u32, l23)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l27 = l4;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            l31 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 70i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 54i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 54i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 3611996045403299955i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 3611996045634844725i64)?;
            ops::i64_store(vm, 0, l32, 48u32, 7881706585693632821i64)?;
            ops::i64_store(vm, 0, l32, 56u32, 7957688057596310629i64)?;
            ops::i32_store8(vm, 0, l32, 64u32, 116i32)?;
            ops::i32_store8(vm, 0, l32, 65u32, 97i32)?;
            ops::i32_store8(vm, 0, l32, 66u32, 105i32)?;
            ops::i32_store8(vm, 0, l32, 67u32, 110i32)?;
            ops::i32_store8(vm, 0, l32, 68u32, 101i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l32, 69u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l27)?;
            ops::i32_store8(vm, 0, l34, 4u32, l28)?;
            ops::i32_store(vm, 0, l34, 8u32, l30)?;
            ops::i64_store(vm, 0, l34, 16u32, l31)?;
            ops::i32_store(vm, 0, l34, 24u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l5, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 6usize, l4, l1, l5, l3, 1i32, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, 0i64, host)?;
    l38 = s_i32_0;
    l39 = l38;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l40 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l40, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l36, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l41 = l4;
                    l42 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    l45 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 60i32, host)?;
                    l46 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 44i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 44i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l46, 16u32, 8746398594471190892i64)?;
                    ops::i64_store(vm, 0, l46, 24u32, 7310021098310300192i64)?;
                    ops::i64_store(vm, 0, l46, 32u32, 7453010376530141299i64)?;
                    ops::i64_store(vm, 0, l46, 40u32, 7598263560126358892i64)?;
                    ops::i64_store(vm, 0, l46, 48u32, 8459856186519152494i64)?;
                    ops::i32_store8(vm, 0, l46, 56u32, 109i32)?;
                    ops::i32_store8(vm, 0, l46, 57u32, 101i32)?;
                    ops::i32_store8(vm, 0, l46, 58u32, 110i32)?;
                    ops::i32_store8(vm, 0, l46, 59u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l46, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l41)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l42)?;
                    ops::i32_store(vm, 0, l48, 8u32, l44)?;
                    ops::i64_store(vm, 0, l48, 16u32, l45)?;
                    ops::i32_store(vm, 0, l48, 24u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l50 = s_i32_0;
            l51 = l4;
            l52 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            l55 = l2;
            l56 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l51)?;
            ops::i32_store8(vm, 0, l57, 4u32, l52)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l57, 8u32, l54)?;
            ops::i64_store(vm, 0, l57, 16u32, l55)?;
            ops::i32_store(vm, 0, l57, 24u32, l56)?;
            l58 = l57;
            return Ok(l58);
        }
    }
    l59 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l36, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l60 = l4;
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            l63 = l62;
            l64 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l65, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l65, 24u32, 3330470413848495136i64)?;
            ops::i64_store(vm, 0, l65, 32u32, 2321945572294214702i64)?;
            ops::i64_store(vm, 0, l65, 40u32, 7310579615589884272i64)?;
            ops::i64_store(vm, 0, l65, 48u32, 7953757303460143218i64)?;
            ops::i32_store8(vm, 0, l65, 56u32, 103i32)?;
            ops::i32_store8(vm, 0, l65, 57u32, 46i32)?;
            ops::i32_store8(vm, 0, l65, 58u32, 115i32)?;
            ops::i32_store8(vm, 0, l65, 59u32, 97i32)?;
            ops::i32_store8(vm, 0, l65, 60u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l65, host)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l60)?;
            ops::i32_store8(vm, 0, l67, 4u32, l61)?;
            ops::i32_store(vm, 0, l67, 8u32, l63)?;
            ops::i64_store(vm, 0, l67, 16u32, l64)?;
            ops::i32_store(vm, 0, l67, 24u32, l66)?;
            l68 = l67;
            return Ok(l68);
        } else {
        }
    }
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, s_i32_3, host)?;
    l69 = 1114371i64;
    l70 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l71 = s_i32_2;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l71, host)?;
    l72 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l73 = l4;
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
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 5u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l81 = l4;
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            l85 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 77i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 61i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 61i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l86, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l86, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l86, 32u32, 7814980523677524083i64)?;
            ops::i64_store(vm, 0, l86, 40u32, 8312273157258944633i64)?;
            ops::i64_store(vm, 0, l86, 48u32, 6998696519749169780i64)?;
            ops::i64_store(vm, 0, l86, 56u32, 2338615488419293042i64)?;
            ops::i64_store(vm, 0, l86, 64u32, 4909035136003499362i64)?;
            ops::i32_store8(vm, 0, l86, 72u32, 99i32)?;
            ops::i32_store8(vm, 0, l86, 73u32, 32i32)?;
            ops::i32_store8(vm, 0, l86, 74u32, 50i32)?;
            ops::i32_store8(vm, 0, l86, 75u32, 53i32)?;
            ops::i32_store8(vm, 0, l86, 76u32, 57i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l86, host)?;
            l87 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, l81)?;
            ops::i32_store8(vm, 0, l88, 4u32, l82)?;
            ops::i32_store(vm, 0, l88, 8u32, l84)?;
            ops::i64_store(vm, 0, l88, 16u32, l85)?;
            ops::i32_store(vm, 0, l88, 24u32, l87)?;
            l89 = l88;
            return Ok(l89);
        } else {
        }
    }
    l90 = ops::i64_add(l5, 1i64);
    l91 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l59, ops::i64_sub(ops::i64_extend_i32_u(s_i32_1), 1i64), s_i32_2, host)?;
            l92 = s_i32_0;
            l93 = 10i64;
            l94 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l95 = s_i32_2;
            ops::i64_store(vm, 0, l95, 0u32, l93)?;
            ops::i64_store(vm, 0, l95, 8u32, l94)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, l92, l95, host)?;
            l96 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l97 = l4;
                    l98 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    l100 = l99;
                    l101 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                    l102 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l97)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l98)?;
                    ops::i32_store(vm, 0, l103, 8u32, l100)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l103, 16u32, l101)?;
                    ops::i32_store(vm, 0, l103, 24u32, l102)?;
                    l104 = l103;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 5u32)?;
            l91 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l105 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l105, l59, host)?;
    'blk_12: {
        if ops::i32_eqz(l91) != 0 {
            l106 = 10i64;
            l107 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l108 = s_i32_1;
            ops::i64_store(vm, 0, l108, 0u32, l106)?;
            ops::i64_store(vm, 0, l108, 8u32, l107)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l105, l108, host)?;
        } else {
        }
    }
    l109 = l4;
    l110 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l105, host)?;
    l111 = s_i32_0;
    l112 = l90;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, l109)?;
    ops::i32_store8(vm, 0, l115, 4u32, l110)?;
    ops::i32_store(vm, 0, l115, 8u32, l111)?;
    ops::i64_store(vm, 0, l115, 16u32, l112)?;
    ops::i32_store(vm, 0, l115, 24u32, l114)?;
    l116 = l115;
    return Ok(l116);
    }

    #[inline(never)]
    pub fn f_80a15ee5b56a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l57: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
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
    let mut l124: i64 = 0i64;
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
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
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
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i64 = 0i64;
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
    let mut l227: i64 = 0i64;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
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
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i64 = 0i64;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i64 = 0i64;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i64 = 0i64;
    let mut l275: i64 = 0i64;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i64 = 0i64;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8675375877332951414i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 7957695011165139568i64)?;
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
            return Ok(l15);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, s_i32_2, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l6, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l18 = s_i32_0;
            l19 = l1;
            l20 = l6;
            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
            l21 = s_i64_0;
            'blk_3: {
                if ops::i64_le_u(l20, l21) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l21, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l22 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l19, l20, l21, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                } else {
                    l25 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                    l30 = s_i32_0;
                    l31 = l5;
                    l32 = 1i32;
                    l33 = l30;
                    s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                    l34 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l37, 4u32, l32)?;
                    ops::i32_store(vm, 0, l37, 8u32, l33)?;
                    ops::i64_store(vm, 0, l37, 16u32, l34)?;
                    ops::i32_store(vm, 0, l37, 24u32, l36)?;
                    l38 = l37;
                    return Ok(l38);
                } else {
                    l39 = l5;
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l44, 24u32, 8511913682519814758i64)?;
                    ops::i64_store(vm, 0, l44, 32u32, 7596573254445526113i64)?;
                    ops::i32_store8(vm, 0, l44, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l44, 41u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l44, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l46, 4u32, l40)?;
                    ops::i32_store(vm, 0, l46, 8u32, l42)?;
                    ops::i64_store(vm, 0, l46, 16u32, l43)?;
                    ops::i32_store(vm, 0, l46, 24u32, l45)?;
                    l47 = l46;
                    return Ok(l47);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                    l48 = s_i32_0;
                    l49 = l5;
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
                    l56 = l55;
                    return Ok(l56);
                } else {
                }
            }
        }
    }
    l57 = 1114652i64;
    l58 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l59 = s_i32_2;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l59, host)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l61 = l5;
            l62 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            l64 = l63;
            l65 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l61)?;
            ops::i32_store8(vm, 0, l67, 4u32, l62)?;
            ops::i32_store(vm, 0, l67, 8u32, l64)?;
            ops::i64_store(vm, 0, l67, 16u32, l65)?;
            ops::i32_store(vm, 0, l67, 24u32, l66)?;
            l68 = l67;
            return Ok(l68);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 5u32)?;
    l69 = s_i32_0;
    l70 = 0i32;
    'blk_8: {
        if ops::i32_eqz(l69) != 0 {
            l71 = 1114388i64;
            l72 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_2;
            ops::i64_store(vm, 0, l73, 0u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l73, host)?;
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l75 = l5;
                    l76 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    l79 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, l75)?;
                    ops::i32_store8(vm, 0, l81, 4u32, l76)?;
                    ops::i32_store(vm, 0, l81, 8u32, l78)?;
                    ops::i64_store(vm, 0, l81, 16u32, l79)?;
                    ops::i32_store(vm, 0, l81, 24u32, l80)?;
                    l82 = l81;
                    return Ok(l82);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 5u32)?;
            l69 = s_i32_0;
            l70 = 1i32;
        } else {
        }
    }
    'blk_10: {
        if l69 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
            l83 = s_i64_0;
            'blk_11: {
                if l70 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l83, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l83, s_i32_2, host)?;
                    l84 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l84, host)?;
                    'blk_13: {
                        if ops::i32_eq(s_i32_0, 262i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l83, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                            'blk_14: {
                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
                                    l86 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l86, 8u32)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                                    l83 = s_i64_0;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                                    'blk_15: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            l87 = 1i64;
                                            l83 = ops::i64_add(l83, 1i64);
                                            'blk_16: {
                                                'blk_17: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                                                    'blk_18: {
                                                        if ops::i64_lt_u(l83, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            s_i32_0 = ops::i64_gt_u(l87, 0i64);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        break 'blk_16;
                                                    }
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l83, s_i32_2, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                    l88 = s_i32_0;
                                                    'blk_19: {
                                                        if ops::i32_eq(l88, 255i32) != 0 {
                                                            l83 = ops::i64_add(l83, 2i64);
                                                        } else {
                                                            'blk_20: {
                                                                if ops::i32_eq(l88, 262i32) != 0 {
                                                                    l87 = ops::i64_add(l87, 1i64);
                                                                } else {
                                                                    'blk_21: {
                                                                        if ops::i32_eq(l88, 263i32) != 0 {
                                                                            l87 = ops::i64_sub(l87, 1i64);
                                                                        } else {
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            l83 = ops::i64_add(l83, 1i64);
                                                        }
                                                    }
                                                    continue 'blk_17;
                                                    break 'blk_17;
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l83, host)?;
                                            l83 = s_i64_0;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                                            l89 = s_i32_0;
                                            l90 = l5;
                                            l91 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l92 = s_i32_0;
                                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                            l93 = l92;
                                            l94 = l2;
                                            l95 = l89;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                            l96 = s_i32_0;
                                            ops::i32_store(vm, 0, l96, 0u32, l90)?;
                                            ops::i32_store8(vm, 0, l96, 4u32, l91)?;
                                            ops::i32_store(vm, 0, l96, 8u32, l93)?;
                                            ops::i64_store(vm, 0, l96, 16u32, l94)?;
                                            ops::i32_store(vm, 0, l96, 24u32, l95)?;
                                            l97 = l96;
                                            return Ok(l97);
                                        }
                                    }
                                }
                            }
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l84, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            'blk_22: {
                                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l83, 1i64), host)?;
                                    l83 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l1, l83, host)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
            'blk_23: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                    l99 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l99, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l3, s_i32_1, host)?;
                    vm.deduct_1(host)?;
                    l100 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                            l101 = s_i32_0;
                            l102 = l5;
                            l103 = 1i32;
                            l104 = l101;
                            s_i64_0 = ops::i64_load(vm, 0, l99, 8u32)?;
                            l105 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, l102)?;
                            ops::i32_store8(vm, 0, l108, 4u32, l103)?;
                            ops::i32_store(vm, 0, l108, 8u32, l104)?;
                            ops::i64_store(vm, 0, l108, 16u32, l105)?;
                            ops::i32_store(vm, 0, l108, 24u32, l107)?;
                            l109 = l108;
                            return Ok(l109);
                        } else {
                            l110 = l5;
                            l111 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            l113 = l112;
                            l114 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
                            l115 = s_i32_0;
                            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                            ops::i32_store(vm, 0, l115, 4u32, 43i32)?;
                            ops::i32_store(vm, 0, l115, 8u32, 43i32)?;
                            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l115, 16u32, 2334111957543710293i64)?;
                            ops::i64_store(vm, 0, l115, 24u32, 7594873770396181609i64)?;
                            ops::i64_store(vm, 0, l115, 32u32, 8243107278864020069i64)?;
                            ops::i64_store(vm, 0, l115, 40u32, 2336920844512751205i64)?;
                            ops::i64_store(vm, 0, l115, 48u32, 7887319652481655620i64)?;
                            ops::i32_store8(vm, 0, l115, 56u32, 101i32)?;
                            ops::i32_store8(vm, 0, l115, 57u32, 110i32)?;
                            ops::i32_store8(vm, 0, l115, 58u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l115, host)?;
                            l116 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, l110)?;
                            ops::i32_store8(vm, 0, l117, 4u32, l111)?;
                            ops::i32_store(vm, 0, l117, 8u32, l113)?;
                            ops::i64_store(vm, 0, l117, 16u32, l114)?;
                            ops::i32_store(vm, 0, l117, 24u32, l116)?;
                            l118 = l117;
                            return Ok(l118);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                    l119 = s_i32_0;
                    l120 = l5;
                    l121 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    l123 = l122;
                    l124 = l2;
                    l125 = l119;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, l120)?;
                    ops::i32_store8(vm, 0, l126, 4u32, l121)?;
                    ops::i32_store(vm, 0, l126, 8u32, l123)?;
                    ops::i64_store(vm, 0, l126, 16u32, l124)?;
                    ops::i32_store(vm, 0, l126, 24u32, l125)?;
                    l127 = l126;
                    return Ok(l127);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l128 = 1114509i64;
    l129 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_2;
    ops::i64_store(vm, 0, l130, 0u32, l128)?;
    ops::i64_store(vm, 0, l130, 8u32, l129)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l130, host)?;
    l131 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 4u32)?;
    'blk_25: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l132 = l5;
            l133 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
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
            return Ok(l139);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 5u32)?;
    l140 = s_i32_0;
    'blk_26: {
        if ops::i32_eqz(l140) != 0 {
            l141 = 1114673i64;
            l142 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l143 = s_i32_2;
            ops::i64_store(vm, 0, l143, 0u32, l141)?;
            ops::i64_store(vm, 0, l143, 8u32, l142)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l143, host)?;
            l144 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l144, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l144, 4u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    vm.deduct_1(host)?;
                    l145 = l5;
                    l146 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                    l148 = l147;
                    l149 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l144, 8u32)?;
                    l150 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store(vm, 0, l151, 0u32, l145)?;
                    ops::i32_store8(vm, 0, l151, 4u32, l146)?;
                    ops::i32_store(vm, 0, l151, 8u32, l148)?;
                    ops::i64_store(vm, 0, l151, 16u32, l149)?;
                    ops::i32_store(vm, 0, l151, 24u32, l150)?;
                    l152 = l151;
                    return Ok(l152);
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l144, 5u32)?;
            l140 = s_i32_0;
        } else {
        }
    }
    'blk_28: {
        if l140 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
            l153 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_29: {
                if ops::i64_ge_u(l153, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l153, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 310i32);
                }
            }
            'blk_30: {
                if s_i32_0 != 0 {
                    l154 = l5;
                    vm.deduct_1(host)?;
                    l155 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l156 = s_i32_0;
                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                    ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                    l157 = l156;
                    l158 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 75i32, host)?;
                    l159 = s_i32_0;
                    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                    ops::i32_store(vm, 0, l159, 4u32, 59i32)?;
                    ops::i32_store(vm, 0, l159, 8u32, 59i32)?;
                    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l159, 16u32, 7954891196368708946i64)?;
                    ops::i64_store(vm, 0, l159, 24u32, 8295751938406113652i64)?;
                    ops::i64_store(vm, 0, l159, 32u32, 7599104626777945189i64)?;
                    ops::i64_store(vm, 0, l159, 40u32, 7152877709699540338i64)?;
                    ops::i64_store(vm, 0, l159, 48u32, 7152892884083094304i64)?;
                    ops::i64_store(vm, 0, l159, 56u32, 7596546865289573152i64)?;
                    ops::i64_store(vm, 0, l159, 64u32, 8243118315558237299i64)?;
                    ops::i32_store8(vm, 0, l159, 72u32, 97i32)?;
                    ops::i32_store8(vm, 0, l159, 73u32, 110i32)?;
                    ops::i32_store8(vm, 0, l159, 74u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l159, host)?;
                    l160 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store(vm, 0, l161, 0u32, l154)?;
                    ops::i32_store8(vm, 0, l161, 4u32, l155)?;
                    ops::i32_store(vm, 0, l161, 8u32, l157)?;
                    ops::i64_store(vm, 0, l161, 16u32, l158)?;
                    ops::i32_store(vm, 0, l161, 24u32, l160)?;
                    l162 = l161;
                    return Ok(l162);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l153, host)?;
            vm.deduct_1(host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
            'blk_31: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
                    l164 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l164, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
                    'blk_32: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            l165 = l5;
                            l166 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l167 = s_i32_0;
                            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                            l168 = l167;
                            l169 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
                            l170 = s_i32_0;
                            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                            ops::i32_store(vm, 0, l170, 4u32, 38i32)?;
                            ops::i32_store(vm, 0, l170, 8u32, 38i32)?;
                            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l170, 16u32, 7308623593077498189i64)?;
                            ops::i64_store(vm, 0, l170, 24u32, 6734134239452405860i64)?;
                            ops::i64_store(vm, 0, l170, 32u32, 8246202458560162080i64)?;
                            ops::i64_store(vm, 0, l170, 40u32, 7598805623977112421i64)?;
                            ops::i32_store8(vm, 0, l170, 48u32, 111i32)?;
                            ops::i32_store8(vm, 0, l170, 49u32, 110i32)?;
                            ops::i32_store8(vm, 0, l170, 50u32, 32i32)?;
                            ops::i32_store8(vm, 0, l170, 51u32, 115i32)?;
                            ops::i32_store8(vm, 0, l170, 52u32, 101i32)?;
                            ops::i32_store8(vm, 0, l170, 53u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l170, host)?;
                            l171 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l172 = s_i32_0;
                            ops::i32_store(vm, 0, l172, 0u32, l165)?;
                            ops::i32_store8(vm, 0, l172, 4u32, l166)?;
                            ops::i32_store(vm, 0, l172, 8u32, l168)?;
                            ops::i64_store(vm, 0, l172, 16u32, l169)?;
                            ops::i32_store(vm, 0, l172, 24u32, l171)?;
                            l173 = l172;
                            return Ok(l173);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l163, 8u32)?;
                            l174 = s_i32_0;
                            l175 = l5;
                            l176 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l177 = s_i32_0;
                            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                            l178 = l177;
                            l179 = l2;
                            l180 = l174;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l181 = s_i32_0;
                            ops::i32_store(vm, 0, l181, 0u32, l175)?;
                            ops::i32_store8(vm, 0, l181, 4u32, l176)?;
                            ops::i32_store(vm, 0, l181, 8u32, l178)?;
                            ops::i64_store(vm, 0, l181, 16u32, l179)?;
                            ops::i32_store(vm, 0, l181, 24u32, l180)?;
                            l182 = l181;
                            return Ok(l182);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            l183 = s_i64_0;
            l184 = ops::i64_sub(l183, 1i64);
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l153, 1i64), host)?;
            l185 = s_i64_0;
            'blk_33: {
                if ops::i64_lt_u(l185, l184) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l185, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 6i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l185, host)?;
                    l186 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l186, 0u32)?;
                    'blk_35: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l186, 4u32)?;
                            l187 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l187, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                            l185 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l186, 0u32)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l188 = l5;
                                    l189 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l190 = s_i32_0;
                                    ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
                                    ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
                                    l191 = l190;
                                    l192 = l2;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
                                    l193 = s_i32_0;
                                    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                                    ops::i32_store(vm, 0, l193, 4u32, 43i32)?;
                                    ops::i32_store(vm, 0, l193, 8u32, 43i32)?;
                                    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l193, 16u32, 7308623593077498189i64)?;
                                    ops::i64_store(vm, 0, l193, 24u32, 7526754601088589924i64)?;
                                    ops::i64_store(vm, 0, l193, 32u32, 8246202458560162080i64)?;
                                    ops::i64_store(vm, 0, l193, 40u32, 7598805623977112421i64)?;
                                    ops::i64_store(vm, 0, l193, 48u32, 7791355334422982255i64)?;
                                    ops::i32_store8(vm, 0, l193, 56u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l193, 57u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l193, 58u32, 116i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l193, host)?;
                                    l194 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l195 = s_i32_0;
                                    ops::i32_store(vm, 0, l195, 0u32, l188)?;
                                    ops::i32_store8(vm, 0, l195, 4u32, l189)?;
                                    ops::i32_store(vm, 0, l195, 8u32, l191)?;
                                    ops::i64_store(vm, 0, l195, 16u32, l192)?;
                                    ops::i32_store(vm, 0, l195, 24u32, l194)?;
                                    l196 = l195;
                                    return Ok(l196);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                    l197 = s_i32_0;
                                    l198 = l5;
                                    l199 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l200 = s_i32_0;
                                    ops::i32_store(vm, 0, l200, 0u32, ops::i32_add(l200, 16i32))?;
                                    ops::i32_store(vm, 0, l200, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l200, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l200, 12u32, 1i32)?;
                                    l201 = l200;
                                    l202 = l2;
                                    l203 = l197;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l204 = s_i32_0;
                                    ops::i32_store(vm, 0, l204, 0u32, l198)?;
                                    ops::i32_store8(vm, 0, l204, 4u32, l199)?;
                                    ops::i32_store(vm, 0, l204, 8u32, l201)?;
                                    ops::i64_store(vm, 0, l204, 16u32, l202)?;
                                    ops::i32_store(vm, 0, l204, 24u32, l203)?;
                                    l205 = l204;
                                    return Ok(l205);
                                }
                            }
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                } else {
                }
            }
            'blk_37: {
                if ops::i64_ge_u(l185, l184) != 0 {
                    l206 = l5;
                    l207 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l208 = s_i32_0;
                    ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l208, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l208, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
                    l209 = l208;
                    l210 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 65i32, host)?;
                    l211 = s_i32_0;
                    ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
                    ops::i32_store(vm, 0, l211, 4u32, 49i32)?;
                    ops::i32_store(vm, 0, l211, 8u32, 49i32)?;
                    ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l211, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l211, 24u32, 2338615488418245733i64)?;
                    ops::i64_store(vm, 0, l211, 32u32, 7575157263497262171i64)?;
                    ops::i64_store(vm, 0, l211, 40u32, 8315178114073370734i64)?;
                    ops::i64_store(vm, 0, l211, 48u32, 7957695015159098981i64)?;
                    ops::i64_store(vm, 0, l211, 56u32, 8316297073563890464i64)?;
                    ops::i32_store8(vm, 0, l211, 64u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l211, host)?;
                    l212 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l213 = s_i32_0;
                    ops::i32_store(vm, 0, l213, 0u32, l206)?;
                    ops::i32_store8(vm, 0, l213, 4u32, l207)?;
                    ops::i32_store(vm, 0, l213, 8u32, l209)?;
                    ops::i64_store(vm, 0, l213, 16u32, l210)?;
                    ops::i32_store(vm, 0, l213, 24u32, l212)?;
                    l214 = l213;
                    return Ok(l214);
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l185, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            'blk_38: {
                if ops::i32_eq(s_i32_0, 262i32) != 0 {
                    l215 = 1i64;
                    l185 = ops::i64_add(l185, 1i64);
                    vm.deduct_1(host)?;
                    'blk_39: {
                        'blk_40: loop {
                            vm.deduct_1(host)?;
                            'blk_41: {
                                if ops::i64_lt_u(l185, l184) != 0 {
                                    s_i32_0 = ops::i64_gt_u(l215, 0i64);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_39;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l185, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l216 = s_i32_0;
                            'blk_42: {
                                if ops::i32_eq(l216, 255i32) != 0 {
                                    l185 = ops::i64_add(l185, 2i64);
                                } else {
                                    'blk_43: {
                                        if ops::i32_eq(l216, 262i32) != 0 {
                                            l215 = ops::i64_add(l215, 1i64);
                                        } else {
                                            'blk_44: {
                                                if ops::i32_eq(l216, 263i32) != 0 {
                                                    l215 = ops::i64_sub(l215, 1i64);
                                                } else {
                                                }
                                            }
                                        }
                                    }
                                    l185 = ops::i64_add(l185, 1i64);
                                }
                            }
                            continue 'blk_40;
                            break 'blk_40;
                        }
                    }
                } else {
                    l185 = ops::i64_add(l185, 1i64);
                }
            }
            l217 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l219 = s_i32_0;
            ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
            ops::i32_store(vm, 0, l219, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l219, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
            l218 = l219;
            'blk_45: {
                'blk_46: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l185, l184)) != 0 {
                        break 'blk_45;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l185, host)?;
                    l185 = s_i64_0;
                    'blk_47: {
                        if ops::i64_ge_u(l185, l184) != 0 {
                            break 'blk_45;
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l185, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    'blk_48: {
                        if ops::i32_eq(s_i32_0, 312i32) != 0 {
                            l185 = ops::i64_add(l185, 1i64);
                            continue 'blk_46;
                        } else {
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_80a15ee5b56a(vm, dispatch, g_map, c_map, l5, l1, l185, l3, l4, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l220 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l220, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l220, 4u32)?;
                    'blk_49: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l221 = l220;
                            return Ok(l221);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l220, 16u32)?;
                    l185 = s_i64_0;
                    'blk_50: {
                        if l4 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l220, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
                            l222 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l222, 0u32)?;
                            'blk_51: {
                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l222, 4u32)?;
                                    l223 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l223, 8u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l220, 8u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                    'blk_52: {
                                        if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l224 = l5;
                                            l225 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l220, 8u32)?;
                                            l226 = s_i32_0;
                                            l227 = l183;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l228 = s_i32_0;
                                            ops::i32_store(vm, 0, l228, 0u32, ops::i32_add(l228, 16i32))?;
                                            ops::i32_store(vm, 0, l228, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l228, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l228, 12u32, 1i32)?;
                                            l229 = l228;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                            l230 = s_i32_0;
                                            ops::i32_store(vm, 0, l230, 0u32, l224)?;
                                            ops::i32_store8(vm, 0, l230, 4u32, l225)?;
                                            ops::i32_store(vm, 0, l230, 8u32, l226)?;
                                            ops::i64_store(vm, 0, l230, 16u32, l227)?;
                                            ops::i32_store(vm, 0, l230, 24u32, l229)?;
                                            l231 = l230;
                                            return Ok(l231);
                                        } else {
                                        }
                                    }
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l222, 8u32)?;
                                    l232 = s_i32_0;
                                }
                            }
                        } else {
                            l233 = l5;
                            l234 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l220, 8u32)?;
                            l235 = s_i32_0;
                            l236 = l183;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l237 = s_i32_0;
                            ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                            ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                            l238 = l237;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l239 = s_i32_0;
                            ops::i32_store(vm, 0, l239, 0u32, l233)?;
                            ops::i32_store8(vm, 0, l239, 4u32, l234)?;
                            ops::i32_store(vm, 0, l239, 8u32, l235)?;
                            ops::i64_store(vm, 0, l239, 16u32, l236)?;
                            ops::i32_store(vm, 0, l239, 24u32, l238)?;
                            l240 = l239;
                            return Ok(l240);
                        }
                    }
                    'blk_53: {
                        if ops::i32_eqz(l217) != 0 {
                            l217 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l220, 8u32)?;
                            l218 = s_i32_0;
                        } else {
                        }
                    }
                    continue 'blk_46;
                    break 'blk_46;
                }
            }
            'blk_54: {
                if ops::i32_eqz(l4) != 0 {
                    s_i32_0 = l217;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_55: {
                if s_i32_0 != 0 {
                    l241 = l5;
                    l242 = 1i32;
                    l243 = l218;
                    l244 = l183;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l245 = s_i32_0;
                    ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
                    ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
                    l246 = l245;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l247 = s_i32_0;
                    ops::i32_store(vm, 0, l247, 0u32, l241)?;
                    ops::i32_store8(vm, 0, l247, 4u32, l242)?;
                    ops::i32_store(vm, 0, l247, 8u32, l243)?;
                    ops::i64_store(vm, 0, l247, 16u32, l244)?;
                    ops::i32_store(vm, 0, l247, 24u32, l246)?;
                    l248 = l247;
                    return Ok(l248);
                } else {
                }
            }
            l249 = l5;
            l250 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l251 = s_i32_0;
            ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
            ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
            l252 = l251;
            l253 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 73i32, host)?;
            l254 = s_i32_0;
            ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
            ops::i32_store(vm, 0, l254, 4u32, 57i32)?;
            ops::i32_store(vm, 0, l254, 8u32, 57i32)?;
            ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l254, 16u32, 7521983764430352206i64)?;
            ops::i64_store(vm, 0, l254, 24u32, 8246202458559704681i64)?;
            ops::i64_store(vm, 0, l254, 32u32, 7598805623977112421i64)?;
            ops::i64_store(vm, 0, l254, 40u32, 7236850772546186863i64)?;
            ops::i64_store(vm, 0, l254, 48u32, 3684053639442098464i64)?;
            ops::i64_store(vm, 0, l254, 56u32, 7152877784033933113i64)?;
            ops::i64_store(vm, 0, l254, 64u32, 8316297072436720928i64)?;
            ops::i32_store8(vm, 0, l254, 72u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l254, host)?;
            l255 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l256 = s_i32_0;
            ops::i32_store(vm, 0, l256, 0u32, l249)?;
            ops::i32_store8(vm, 0, l256, 4u32, l250)?;
            ops::i32_store(vm, 0, l256, 8u32, l252)?;
            ops::i64_store(vm, 0, l256, 16u32, l253)?;
            ops::i32_store(vm, 0, l256, 24u32, l255)?;
            l257 = l256;
            return Ok(l257);
        } else {
        }
    }
    l258 = 1114368i64;
    l259 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l260 = s_i32_2;
    ops::i64_store(vm, 0, l260, 0u32, l258)?;
    ops::i64_store(vm, 0, l260, 8u32, l259)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l260, host)?;
    l261 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l261, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l261, 4u32)?;
    vm.deduct_1(host)?;
    'blk_56: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l262 = l5;
            l263 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l264 = s_i32_0;
            ops::i32_store(vm, 0, l264, 0u32, ops::i32_add(l264, 16i32))?;
            ops::i32_store(vm, 0, l264, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l264, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l264, 12u32, 1i32)?;
            l265 = l264;
            l266 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l261, 8u32)?;
            l267 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l268 = s_i32_0;
            ops::i32_store(vm, 0, l268, 0u32, l262)?;
            ops::i32_store8(vm, 0, l268, 4u32, l263)?;
            ops::i32_store(vm, 0, l268, 8u32, l265)?;
            ops::i64_store(vm, 0, l268, 16u32, l266)?;
            ops::i32_store(vm, 0, l268, 24u32, l267)?;
            l269 = l268;
            return Ok(l269);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l261, 5u32)?;
    'blk_57: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 13usize, l5, l1, l6, l3, host)?;
            l270 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l270, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l270, 4u32)?;
            'blk_58: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l271 = l270;
                    return Ok(l271);
                } else {
                }
            }
            l272 = l5;
            l273 = 1i32;
            l274 = 1114376i64;
            l275 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l276 = s_i32_0;
            ops::i64_store(vm, 0, l276, 0u32, l274)?;
            ops::i64_store(vm, 0, l276, 8u32, l275)?;
            s_i32_1 = ops::i32_load(vm, 0, l270, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l276, s_i32_1, host)?;
            l277 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l270, 16u32)?;
            l278 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l279 = s_i32_0;
            ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
            ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
            l280 = l279;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l281 = s_i32_0;
            ops::i32_store(vm, 0, l281, 0u32, l272)?;
            ops::i32_store8(vm, 0, l281, 4u32, l273)?;
            ops::i32_store(vm, 0, l281, 8u32, l277)?;
            ops::i64_store(vm, 0, l281, 16u32, l278)?;
            ops::i32_store(vm, 0, l281, 24u32, l280)?;
            l282 = l281;
            return Ok(l282);
        } else {
        }
    }
    l283 = l5;
    l284 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l285 = s_i32_0;
    ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
    ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
    l286 = l285;
    l287 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l288 = s_i32_0;
    ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
    ops::i32_store(vm, 0, l288, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l288, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l288, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l288, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l288, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l288, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l288, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l288, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l288, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l288, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l288, host)?;
    l289 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l290 = s_i32_0;
    ops::i32_store(vm, 0, l290, 0u32, l283)?;
    ops::i32_store8(vm, 0, l290, 4u32, l284)?;
    ops::i32_store(vm, 0, l290, 8u32, l286)?;
    ops::i64_store(vm, 0, l290, 16u32, l287)?;
    ops::i32_store(vm, 0, l290, 24u32, l289)?;
    l291 = l290;
    return Ok(l291);
    }

    #[inline(never)]
    pub fn f_9fe34d5bc31d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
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
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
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
    let mut l67: i64 = 0i64;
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
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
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
    let mut l112: i32 = 0i32;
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
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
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
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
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
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i64 = 0i64;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i64 = 0i64;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i64 = 0i64;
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
    let mut l266: i64 = 0i64;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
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
    let mut l286: i64 = 0i64;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i64 = 0i64;
    let mut l292: i64 = 0i64;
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
    let mut l308: i64 = 0i64;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i64 = 0i64;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i64 = 0i64;
    let mut l327: i64 = 0i64;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i64 = 0i64;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i64 = 0i64;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i64 = 0i64;
    let mut l353: i64 = 0i64;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i64 = 0i64;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i64 = 0i64;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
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
    let mut l398: i64 = 0i64;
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
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i64 = 0i64;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l7 = l0;
    l8 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), l2), host)?;
    l9 = s_i32_0;
    l10 = l2;
    l11 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l12 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l12)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, l10, host)?;
            l10 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l10, l12) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l10, s_i32_2, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l14 = l7;
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    l18 = l8;
                    l19 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 67i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 67i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l20, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l20, 24u32, 8243124909658808421i64)?;
                    ops::i64_store(vm, 0, l20, 32u32, 8391736016636110196i64)?;
                    ops::i64_store(vm, 0, l20, 40u32, 7142834830620061289i64)?;
                    ops::i64_store(vm, 0, l20, 48u32, 8462094514329837928i64)?;
                    ops::i64_store(vm, 0, l20, 56u32, 8742366960238486638i64)?;
                    ops::i64_store(vm, 0, l20, 64u32, 7021788157996004467i64)?;
                    ops::i64_store(vm, 0, l20, 72u32, 8318255638759106672i64)?;
                    ops::i32_store8(vm, 0, l20, 80u32, 104i32)?;
                    ops::i32_store8(vm, 0, l20, 81u32, 111i32)?;
                    ops::i32_store8(vm, 0, l20, 82u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l14)?;
                    ops::i32_store8(vm, 0, l22, 4u32, l15)?;
                    ops::i32_store(vm, 0, l22, 8u32, l17)?;
                    ops::i32_store(vm, 0, l22, 12u32, l18)?;
                    ops::i64_store(vm, 0, l22, 16u32, l19)?;
                    ops::i32_store(vm, 0, l22, 24u32, l21)?;
                    l23 = l22;
                    return Ok(l23);
                } else {
                }
            }
            'blk_5: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l4, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l25 = l7;
                            l26 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                            l28 = l27;
                            l29 = l8;
                            l30 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                            l31 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l25)?;
                            ops::i32_store8(vm, 0, l32, 4u32, l26)?;
                            ops::i32_store(vm, 0, l32, 8u32, l28)?;
                            ops::i32_store(vm, 0, l32, 12u32, l29)?;
                            ops::i64_store(vm, 0, l32, 16u32, l30)?;
                            ops::i32_store(vm, 0, l32, 24u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 5u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l11 = 1i32;
                            l10 = ops::i64_add(l10, 1i64);
                            break 'blk_1;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
            l34 = s_i32_0;
            'blk_8: {
                if ops::i32_eq(l34, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l34, 2239i32);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l35 = ops::i64_add(l10, 1i64);
                    'blk_10: {
                        if ops::i64_ge_u(l35, l12) != 0 {
                            l36 = l7;
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            l39 = l38;
                            l40 = l8;
                            l41 = l10;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 52i32, host)?;
                            l42 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l42, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l42, 24u32, 2334395545444115744i64)?;
                            ops::i64_store(vm, 0, l42, 32u32, 7955925875246722932i64)?;
                            ops::i64_store(vm, 0, l42, 40u32, 8458727000962712608i64)?;
                            ops::i32_store8(vm, 0, l42, 48u32, 109i32)?;
                            ops::i32_store8(vm, 0, l42, 49u32, 101i32)?;
                            ops::i32_store8(vm, 0, l42, 50u32, 110i32)?;
                            ops::i32_store8(vm, 0, l42, 51u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l42, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, l36)?;
                            ops::i32_store8(vm, 0, l44, 4u32, l37)?;
                            ops::i32_store(vm, 0, l44, 8u32, l39)?;
                            ops::i32_store(vm, 0, l44, 12u32, l40)?;
                            ops::i64_store(vm, 0, l44, 16u32, l41)?;
                            ops::i32_store(vm, 0, l44, 24u32, l43)?;
                            l45 = l44;
                            return Ok(l45);
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l35, s_i32_2, host)?;
                    l46 = s_i32_0;
                    'blk_11: {
                        if ops::i32_eq(l34, 2239i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l46, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l47 = ops::i64_add(l10, 2i64);
                            'blk_13: {
                                if ops::i64_ge_u(l47, l12) != 0 {
                                    l48 = l7;
                                    l49 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l50 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                    l51 = l50;
                                    l52 = l8;
                                    l53 = l10;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 60i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                    ops::i32_store(vm, 0, l54, 4u32, 44i32)?;
                                    ops::i32_store(vm, 0, l54, 8u32, 44i32)?;
                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l54, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l54, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l54, 32u32, 7152877783871678049i64)?;
                                    ops::i64_store(vm, 0, l54, 40u32, 7955925646770844192i64)?;
                                    ops::i64_store(vm, 0, l54, 48u32, 8458727000962712608i64)?;
                                    ops::i32_store8(vm, 0, l54, 56u32, 109i32)?;
                                    ops::i32_store8(vm, 0, l54, 57u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l54, 58u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l54, 59u32, 116i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l54, host)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l48)?;
                                    ops::i32_store8(vm, 0, l56, 4u32, l49)?;
                                    ops::i32_store(vm, 0, l56, 8u32, l51)?;
                                    ops::i32_store(vm, 0, l56, 12u32, l52)?;
                                    ops::i64_store(vm, 0, l56, 16u32, l53)?;
                                    ops::i32_store(vm, 0, l56, 24u32, l55)?;
                                    l57 = l56;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l47, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l9, s_i32_1, host)?;
                            vm.deduct_1(host)?;
                            l10 = ops::i64_add(l47, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l9, l46, host)?;
                            l10 = ops::i64_add(l35, 1i64);
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l9, l13, host)?;
                    vm.deduct_1(host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l58 = 1114348i64;
            vm.deduct_1(host)?;
            l59 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l60 = s_i32_2;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l62 = l7;
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    l66 = l8;
                    l67 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l69, 4u32, l63)?;
                    ops::i32_store(vm, 0, l69, 8u32, l65)?;
                    ops::i32_store(vm, 0, l69, 12u32, l66)?;
                    ops::i64_store(vm, 0, l69, 16u32, l67)?;
                    ops::i32_store(vm, 0, l69, 24u32, l68)?;
                    l70 = l69;
                    return Ok(l70);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 5u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l71 = l7;
                    l72 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    l74 = l73;
                    l75 = l8;
                    l76 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 72i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 56i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 56i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l77, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l77, 24u32, 3689046655486682213i64)?;
                    ops::i64_store(vm, 0, l77, 32u32, 7214877027816972342i64)?;
                    ops::i64_store(vm, 0, l77, 40u32, 2987133834760643439i64)?;
                    ops::i64_store(vm, 0, l77, 48u32, 8391735975095138080i64)?;
                    ops::i64_store(vm, 0, l77, 56u32, 7956004993090284832i64)?;
                    ops::i64_store(vm, 0, l77, 64u32, 3833462822508175463i64)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l77, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l79, 4u32, l72)?;
                    ops::i32_store(vm, 0, l79, 8u32, l74)?;
                    ops::i32_store(vm, 0, l79, 12u32, l75)?;
                    ops::i64_store(vm, 0, l79, 16u32, l76)?;
                    ops::i32_store(vm, 0, l79, 24u32, l78)?;
                    l80 = l79;
                    return Ok(l80);
                } else {
                }
            }
            l81 = 1114654i64;
            l82 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l83 = s_i32_2;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l83, host)?;
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l85 = l7;
                    l86 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    l88 = l87;
                    l89 = l8;
                    l90 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                    l91 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, l85)?;
                    ops::i32_store8(vm, 0, l92, 4u32, l86)?;
                    ops::i32_store(vm, 0, l92, 8u32, l88)?;
                    ops::i32_store(vm, 0, l92, 12u32, l89)?;
                    ops::i64_store(vm, 0, l92, 16u32, l90)?;
                    ops::i32_store(vm, 0, l92, 24u32, l91)?;
                    l93 = l92;
                    return Ok(l93);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 5u32)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l94 = l7;
                    l95 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    l97 = l96;
                    l98 = l8;
                    l99 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 81i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 65i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 65i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l100, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l100, 24u32, 3761948674454742117i64)?;
                    ops::i64_store(vm, 0, l100, 32u32, 2338610071789379634i64)?;
                    ops::i64_store(vm, 0, l100, 40u32, 7594873770396181609i64)?;
                    ops::i64_store(vm, 0, l100, 48u32, 7309464668146266725i64)?;
                    ops::i64_store(vm, 0, l100, 56u32, 8462097074047361065i64)?;
                    ops::i64_store(vm, 0, l100, 64u32, 7595430123062239348i64)?;
                    ops::i64_store(vm, 0, l100, 72u32, 3761948674454742894i64)?;
                    ops::i32_store8(vm, 0, l100, 80u32, 49i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l100, host)?;
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, l94)?;
                    ops::i32_store8(vm, 0, l102, 4u32, l95)?;
                    ops::i32_store(vm, 0, l102, 8u32, l97)?;
                    ops::i32_store(vm, 0, l102, 12u32, l98)?;
                    ops::i64_store(vm, 0, l102, 16u32, l99)?;
                    ops::i32_store(vm, 0, l102, 24u32, l101)?;
                    l103 = l102;
                    return Ok(l103);
                } else {
                }
            }
            vm.deduct_1(host)?;
            l104 = 1114347i64;
            l105 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l106 = s_i32_2;
            ops::i64_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l106, host)?;
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l108 = l7;
                    l109 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    l112 = l8;
                    l113 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l115, 4u32, l109)?;
                    ops::i32_store(vm, 0, l115, 8u32, l111)?;
                    ops::i32_store(vm, 0, l115, 12u32, l112)?;
                    ops::i64_store(vm, 0, l115, 16u32, l113)?;
                    ops::i32_store(vm, 0, l115, 24u32, l114)?;
                    l116 = l115;
                    return Ok(l116);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 5u32)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    l117 = 1114348i64;
                    l118 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l119 = s_i32_4;
                    ops::i64_store(vm, 0, l119, 0u32, l117)?;
                    ops::i64_store(vm, 0, l119, 8u32, l118)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_9fe34d5bc31d(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l119, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l120 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l120, 4u32)?;
                    'blk_21: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l121 = l120;
                            return Ok(l121);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l120, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l120, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l120, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l122 = 1114653i64;
            l123 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l124 = s_i32_2;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l124, host)?;
            l125 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
            'blk_22: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l126 = l7;
                    l127 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    l129 = l128;
                    l130 = l8;
                    l131 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                    l132 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store(vm, 0, l133, 0u32, l126)?;
                    ops::i32_store8(vm, 0, l133, 4u32, l127)?;
                    ops::i32_store(vm, 0, l133, 8u32, l129)?;
                    ops::i32_store(vm, 0, l133, 12u32, l130)?;
                    ops::i64_store(vm, 0, l133, 16u32, l131)?;
                    ops::i32_store(vm, 0, l133, 24u32, l132)?;
                    l134 = l133;
                    return Ok(l134);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 5u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    l135 = 1114654i64;
                    l136 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l137 = s_i32_4;
                    ops::i64_store(vm, 0, l137, 0u32, l135)?;
                    ops::i64_store(vm, 0, l137, 8u32, l136)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_9fe34d5bc31d(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l137, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l138 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l138, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l138, 4u32)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l139 = l138;
                            return Ok(l139);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l138, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l138, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l138, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_25: {
                if ops::i32_eq(l34, 270i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l1, l10, host)?;
                    l140 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l140, 0u32)?;
                    'blk_26: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l140, 4u32)?;
                            l141 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l141, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, s_i64_1, host)?;
                            l142 = s_i64_0;
                            'blk_27: {
                                if ops::i64_lt_u(l142, l12) != 0 {
                                    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l142, s_i32_3, host)?;
                                    l143 = 1114381i64;
                                    l144 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l145 = s_i32_2;
                                    ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, s_i32_1, l145, host)?;
                                    l146 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l146, 0u32)?;
                                    l7 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 4u32)?;
                                    'blk_28: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l147 = l7;
                                            l148 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l149 = s_i32_0;
                                            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                                            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                                            l150 = l149;
                                            l151 = l8;
                                            l152 = l10;
                                            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
                                            l153 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                            l154 = s_i32_0;
                                            ops::i32_store(vm, 0, l154, 0u32, l147)?;
                                            ops::i32_store8(vm, 0, l154, 4u32, l148)?;
                                            ops::i32_store(vm, 0, l154, 8u32, l150)?;
                                            ops::i32_store(vm, 0, l154, 12u32, l151)?;
                                            ops::i64_store(vm, 0, l154, 16u32, l152)?;
                                            ops::i32_store(vm, 0, l154, 24u32, l153)?;
                                            l155 = l154;
                                            return Ok(l155);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 5u32)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 15usize, l7, l1, ops::i64_add(l142, 1i64), l8, 0i32, host)?;
                                            l156 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l156, 0u32)?;
                                            l7 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 4u32)?;
                                            'blk_30: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l157 = l7;
                                                    l158 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l159 = s_i32_0;
                                                    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                                                    ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                                                    l160 = l159;
                                                    l161 = l8;
                                                    l162 = l10;
                                                    s_i32_0 = ops::i32_load(vm, 0, l156, 24u32)?;
                                                    l163 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                                    l164 = s_i32_0;
                                                    ops::i32_store(vm, 0, l164, 0u32, l157)?;
                                                    ops::i32_store8(vm, 0, l164, 4u32, l158)?;
                                                    ops::i32_store(vm, 0, l164, 8u32, l160)?;
                                                    ops::i32_store(vm, 0, l164, 12u32, l161)?;
                                                    ops::i64_store(vm, 0, l164, 16u32, l162)?;
                                                    ops::i32_store(vm, 0, l164, 24u32, l163)?;
                                                    l165 = l164;
                                                    return Ok(l165);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                            l166 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l166, l8, host)?;
                                            l167 = l5;
                                            s_i32_1 = ops::i32_load(vm, 0, l141, 0u32)?;
                                            l168 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l156, 8u32)?;
                                            l169 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l170 = s_i32_1;
                                            ops::i64_store(vm, 0, l170, 0u32, l167)?;
                                            ops::i32_store(vm, 0, l170, 8u32, l168)?;
                                            ops::i32_store(vm, 0, l170, 12u32, l169)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l166, l170, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l166, host)?;
                                            l8 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l156, 16u32)?;
                                            l10 = s_i64_0;
                                            continue 'blk_2;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l171 = l1;
                            l172 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l141, 8u32)?;
                            l173 = s_i64_0;
                            'blk_31: {
                                if ops::i64_le_u(l172, l173) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l171, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l173, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            vm.deduct_1(host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l174 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l171, l172, l173, host)?;
                                    l175 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l176 = s_i32_0;
                                    ops::i32_store8(vm, 0, l176, 0u32, l174)?;
                                    ops::i32_store(vm, 0, l176, 4u32, l175)?;
                                    s_i32_0 = l176;
                                } else {
                                    l177 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l178 = s_i32_0;
                                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                    l179 = l178;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l180 = s_i32_0;
                                    ops::i32_store8(vm, 0, l180, 0u32, l177)?;
                                    ops::i32_store(vm, 0, l180, 4u32, l179)?;
                                    s_i32_0 = l180;
                                }
                            }
                            l181 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l181, 4u32)?;
                                    l182 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l182, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l141, 8u32)?;
                            l10 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l140, 8u32)?;
                            l183 = s_i32_0;
                            l184 = l7;
                            l185 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l186 = s_i32_0;
                            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                            ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                            l187 = l186;
                            l188 = l8;
                            vm.deduct_1(host)?;
                            l189 = l10;
                            l190 = l183;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l191 = s_i32_0;
                            ops::i32_store(vm, 0, l191, 0u32, l184)?;
                            ops::i32_store8(vm, 0, l191, 4u32, l185)?;
                            ops::i32_store(vm, 0, l191, 8u32, l187)?;
                            ops::i32_store(vm, 0, l191, 12u32, l188)?;
                            ops::i64_store(vm, 0, l191, 16u32, l189)?;
                            ops::i32_store(vm, 0, l191, 24u32, l190)?;
                            l192 = l191;
                            return Ok(l192);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l193 = 1114380i64;
            l194 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l195 = s_i32_2;
            ops::i64_store(vm, 0, l195, 0u32, l193)?;
            ops::i64_store(vm, 0, l195, 8u32, l194)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l195, host)?;
            l196 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l196, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l196, 4u32)?;
            'blk_34: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l197 = l7;
                    l198 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l199 = s_i32_0;
                    ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                    l200 = l199;
                    l201 = l8;
                    l202 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l196, 8u32)?;
                    l203 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l204 = s_i32_0;
                    ops::i32_store(vm, 0, l204, 0u32, l197)?;
                    ops::i32_store8(vm, 0, l204, 4u32, l198)?;
                    ops::i32_store(vm, 0, l204, 8u32, l200)?;
                    ops::i32_store(vm, 0, l204, 12u32, l201)?;
                    ops::i64_store(vm, 0, l204, 16u32, l202)?;
                    ops::i32_store(vm, 0, l204, 24u32, l203)?;
                    l205 = l204;
                    return Ok(l205);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l196, 5u32)?;
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, ops::i64_add(l10, 1i64), host)?;
                    l206 = s_i64_0;
                    l207 = 0i32;
                    vm.deduct_1(host)?;
                    'blk_36: {
                        if ops::i64_lt_u(l206, l12) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l206, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l207 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, ops::i64_add(l206, 1i64), host)?;
                            l206 = s_i64_0;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l1, l206, host)?;
                    l208 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l208, 0u32)?;
                    'blk_38: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l208, 4u32)?;
                            l209 = s_i32_0;
                            s_i32_0 = l209;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l208, 8u32)?;
                            l210 = s_i32_0;
                            l211 = l7;
                            l212 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l213 = s_i32_0;
                            ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
                            ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
                            l214 = l213;
                            l215 = l8;
                            l216 = l10;
                            l217 = l210;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l218 = s_i32_0;
                            ops::i32_store(vm, 0, l218, 0u32, l211)?;
                            ops::i32_store8(vm, 0, l218, 4u32, l212)?;
                            ops::i32_store(vm, 0, l218, 8u32, l214)?;
                            ops::i32_store(vm, 0, l218, 12u32, l215)?;
                            ops::i64_store(vm, 0, l218, 16u32, l216)?;
                            ops::i32_store(vm, 0, l218, 24u32, l217)?;
                            l219 = l218;
                            return Ok(l219);
                        }
                    }
                    l220 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l220, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, s_i64_1, host)?;
                    l206 = s_i64_0;
                    'blk_39: {
                        if l207 != 0 {
                            'blk_40: {
                                if ops::i64_ge_u(l206, l12) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l206, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                                }
                            }
                            'blk_41: {
                                if s_i32_0 != 0 {
                                    l221 = l7;
                                    l222 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l223 = s_i32_0;
                                    ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                                    ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                                    l224 = l223;
                                    l225 = l8;
                                    l226 = l10;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 70i32, host)?;
                                    l227 = s_i32_0;
                                    ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
                                    ops::i32_store(vm, 0, l227, 4u32, 54i32)?;
                                    ops::i32_store(vm, 0, l227, 8u32, 54i32)?;
                                    ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l227, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l227, 24u32, 3330470413848495136i64)?;
                                    ops::i64_store(vm, 0, l227, 32u32, 2321945572294214702i64)?;
                                    ops::i64_store(vm, 0, l227, 40u32, 7021147503595776358i64)?;
                                    ops::i64_store(vm, 0, l227, 48u32, 2338042707150987634i64)?;
                                    ops::i64_store(vm, 0, l227, 56u32, 3343762613050830441i64)?;
                                    ops::i32_store8(vm, 0, l227, 64u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l227, 65u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l227, 66u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l227, 67u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l227, 68u32, 103i32)?;
                                    ops::i32_store8(vm, 0, l227, 69u32, 110i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l227, host)?;
                                    l228 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l229 = s_i32_0;
                                    ops::i32_store(vm, 0, l229, 0u32, l221)?;
                                    ops::i32_store8(vm, 0, l229, 4u32, l222)?;
                                    ops::i32_store(vm, 0, l229, 8u32, l224)?;
                                    ops::i32_store(vm, 0, l229, 12u32, l225)?;
                                    ops::i64_store(vm, 0, l229, 16u32, l226)?;
                                    ops::i32_store(vm, 0, l229, 24u32, l228)?;
                                    l230 = l229;
                                    return Ok(l230);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, ops::i64_add(l206, 1i64), host)?;
                            l206 = s_i64_0;
                        } else {
                        }
                    }
                    l231 = 0i32;
                    'blk_42: {
                        if ops::i64_lt_u(l206, l12) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l206, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_43: {
                        if s_i32_0 != 0 {
                            l231 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, ops::i64_add(l206, 1i64), host)?;
                            l206 = s_i64_0;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 15usize, l7, l1, l206, l8, 0i32, host)?;
                    l232 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l232, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l232, 4u32)?;
                    'blk_44: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            vm.deduct_1(host)?;
                            l233 = l7;
                            l234 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l235 = s_i32_0;
                            ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                            ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                            l236 = l235;
                            l237 = l8;
                            l238 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l232, 24u32)?;
                            l239 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l240 = s_i32_0;
                            ops::i32_store(vm, 0, l240, 0u32, l233)?;
                            ops::i32_store8(vm, 0, l240, 4u32, l234)?;
                            ops::i32_store(vm, 0, l240, 8u32, l236)?;
                            ops::i32_store(vm, 0, l240, 12u32, l237)?;
                            ops::i64_store(vm, 0, l240, 16u32, l238)?;
                            ops::i32_store(vm, 0, l240, 24u32, l239)?;
                            l241 = l240;
                            return Ok(l241);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l232, 16u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, s_i64_1, host)?;
                    l206 = s_i64_0;
                    'blk_45: {
                        if l231 != 0 {
                            'blk_46: {
                                if ops::i64_ge_u(l206, l12) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l206, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    l242 = l7;
                                    l243 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l244 = s_i32_0;
                                    ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
                                    ops::i32_store(vm, 0, l244, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l244, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
                                    l245 = l244;
                                    l246 = l8;
                                    l247 = l10;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 71i32, host)?;
                                    l248 = s_i32_0;
                                    ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
                                    ops::i32_store(vm, 0, l248, 4u32, 55i32)?;
                                    ops::i32_store(vm, 0, l248, 8u32, 55i32)?;
                                    ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l248, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l248, 24u32, 3330470413848495136i64)?;
                                    ops::i64_store(vm, 0, l248, 32u32, 2321945572294214702i64)?;
                                    ops::i64_store(vm, 0, l248, 40u32, 8079568156980634995i64)?;
                                    ops::i64_store(vm, 0, l248, 48u32, 8243122671947182689i64)?;
                                    ops::i64_store(vm, 0, l248, 56u32, 7453001550373218592i64)?;
                                    ops::i32_store8(vm, 0, l248, 64u32, 46i32)?;
                                    ops::i32_store8(vm, 0, l248, 65u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l248, 66u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l248, 67u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l248, 68u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l248, 69u32, 103i32)?;
                                    ops::i32_store8(vm, 0, l248, 70u32, 110i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l248, host)?;
                                    l249 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l250 = s_i32_0;
                                    ops::i32_store(vm, 0, l250, 0u32, l242)?;
                                    ops::i32_store8(vm, 0, l250, 4u32, l243)?;
                                    ops::i32_store(vm, 0, l250, 8u32, l245)?;
                                    ops::i32_store(vm, 0, l250, 12u32, l246)?;
                                    ops::i64_store(vm, 0, l250, 16u32, l247)?;
                                    ops::i32_store(vm, 0, l250, 24u32, l249)?;
                                    l251 = l250;
                                    return Ok(l251);
                                } else {
                                }
                            }
                            l206 = ops::i64_add(l206, 1i64);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                    l252 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l252, l8, host)?;
                    l253 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l220, 0u32)?;
                    l254 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l232, 8u32)?;
                    l255 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l256 = s_i32_1;
                    ops::i64_store(vm, 0, l256, 0u32, l253)?;
                    ops::i32_store(vm, 0, l256, 8u32, l254)?;
                    ops::i32_store(vm, 0, l256, 12u32, l255)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l252, l256, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l252, host)?;
                    l8 = s_i32_0;
                    l10 = l206;
                    continue 'blk_2;
                } else {
                }
            }
            l257 = 1114368i64;
            l258 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l259 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l259, 0u32, l257)?;
            ops::i64_store(vm, 0, l259, 8u32, l258)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l259, host)?;
            l260 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l260, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l260, 4u32)?;
            'blk_48: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l261 = l7;
                    l262 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l263 = s_i32_0;
                    ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                    ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                    l264 = l263;
                    l265 = l8;
                    l266 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l260, 8u32)?;
                    l267 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l268 = s_i32_0;
                    ops::i32_store(vm, 0, l268, 0u32, l261)?;
                    ops::i32_store8(vm, 0, l268, 4u32, l262)?;
                    ops::i32_store(vm, 0, l268, 8u32, l264)?;
                    ops::i32_store(vm, 0, l268, 12u32, l265)?;
                    ops::i64_store(vm, 0, l268, 16u32, l266)?;
                    ops::i32_store(vm, 0, l268, 24u32, l267)?;
                    l269 = l268;
                    return Ok(l269);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l260, 5u32)?;
            'blk_49: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l7, l13, host)?;
                    l270 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l270, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l270, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, 2i32, host)?;
                    'blk_50: {
                        if s_i32_0 != 0 {
                            l271 = l7;
                            l272 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l273 = s_i32_0;
                            ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                            ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                            l274 = l273;
                            l275 = l8;
                            l276 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l270, 8u32)?;
                            l277 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l278 = s_i32_0;
                            ops::i32_store(vm, 0, l278, 0u32, l271)?;
                            ops::i32_store8(vm, 0, l278, 4u32, l272)?;
                            ops::i32_store(vm, 0, l278, 8u32, l274)?;
                            ops::i32_store(vm, 0, l278, 12u32, l275)?;
                            ops::i64_store(vm, 0, l278, 16u32, l276)?;
                            ops::i32_store(vm, 0, l278, 24u32, l277)?;
                            l279 = l278;
                            return Ok(l279);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 20usize, l7, l1, l10, l8, host)?;
                    l280 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l280, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l280, 4u32)?;
                    'blk_51: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l281 = l7;
                            l282 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l283 = s_i32_0;
                            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
                            ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
                            l284 = l283;
                            l285 = l8;
                            l286 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l280, 24u32)?;
                            l287 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l288 = s_i32_0;
                            ops::i32_store(vm, 0, l288, 0u32, l281)?;
                            ops::i32_store8(vm, 0, l288, 4u32, l282)?;
                            ops::i32_store(vm, 0, l288, 8u32, l284)?;
                            ops::i32_store(vm, 0, l288, 12u32, l285)?;
                            ops::i64_store(vm, 0, l288, 16u32, l286)?;
                            ops::i32_store(vm, 0, l288, 24u32, l287)?;
                            l289 = l288;
                            return Ok(l289);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l270, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, 1i32, host)?;
                    'blk_52: {
                        if s_i32_0 != 0 {
                            l290 = l1;
                            l291 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l280, 16u32)?;
                            l292 = s_i64_0;
                            'blk_53: {
                                if ops::i64_le_u(l291, l292) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l290, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l292, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_54: {
                                if s_i32_0 != 0 {
                                    l293 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l290, l291, l292, host)?;
                                    l294 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l295 = s_i32_0;
                                    ops::i32_store8(vm, 0, l295, 0u32, l293)?;
                                    ops::i32_store(vm, 0, l295, 4u32, l294)?;
                                    s_i32_0 = l295;
                                } else {
                                    l296 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l297 = s_i32_0;
                                    ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                                    ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                                    l298 = l297;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l299 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l299, 0u32, l296)?;
                                    ops::i32_store(vm, 0, l299, 4u32, l298)?;
                                    s_i32_0 = l299;
                                }
                            }
                            l300 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l300, 0u32)?;
                            'blk_55: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l300, 4u32)?;
                                    l301 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l270, 5u32)?;
                                    'blk_56: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l270, 12u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l7, s_i32_1, l301, host)?;
                                        } else {
                                            s_i32_1 = ops::i32_load(vm, 0, l270, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 22usize, l7, s_i32_1, l301, host)?;
                                        }
                                    }
                                    l302 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l302, 0u32)?;
                                    l7 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l302, 4u32)?;
                                    'blk_57: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l303 = l7;
                                            l304 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l305 = s_i32_0;
                                            ops::i32_store(vm, 0, l305, 0u32, ops::i32_add(l305, 16i32))?;
                                            ops::i32_store(vm, 0, l305, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l305, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l305, 12u32, 1i32)?;
                                            l306 = l305;
                                            l307 = l8;
                                            l308 = l10;
                                            s_i32_0 = ops::i32_load(vm, 0, l302, 8u32)?;
                                            l309 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                            l310 = s_i32_0;
                                            ops::i32_store(vm, 0, l310, 0u32, l303)?;
                                            ops::i32_store8(vm, 0, l310, 4u32, l304)?;
                                            ops::i32_store(vm, 0, l310, 8u32, l306)?;
                                            ops::i32_store(vm, 0, l310, 12u32, l307)?;
                                            ops::i64_store(vm, 0, l310, 16u32, l308)?;
                                            ops::i32_store(vm, 0, l310, 24u32, l309)?;
                                            l311 = l310;
                                            return Ok(l311);
                                        } else {
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l302, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l280, 16u32)?;
                                    l10 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l280, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l280, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l312 = 1114652i64;
            l313 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l314 = s_i32_2;
            ops::i64_store(vm, 0, l314, 0u32, l312)?;
            ops::i64_store(vm, 0, l314, 8u32, l313)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l314, host)?;
            l315 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l315, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l315, 4u32)?;
            'blk_58: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l316 = l7;
                    l317 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l318 = s_i32_0;
                    ops::i32_store(vm, 0, l318, 0u32, ops::i32_add(l318, 16i32))?;
                    ops::i32_store(vm, 0, l318, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l318, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l318, 12u32, 1i32)?;
                    l319 = l318;
                    l320 = l8;
                    l321 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l315, 8u32)?;
                    l322 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l323 = s_i32_0;
                    ops::i32_store(vm, 0, l323, 0u32, l316)?;
                    ops::i32_store8(vm, 0, l323, 4u32, l317)?;
                    ops::i32_store(vm, 0, l323, 8u32, l319)?;
                    ops::i32_store(vm, 0, l323, 12u32, l320)?;
                    ops::i64_store(vm, 0, l323, 16u32, l321)?;
                    ops::i32_store(vm, 0, l323, 24u32, l322)?;
                    l324 = l323;
                    return Ok(l324);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l315, 5u32)?;
            l325 = s_i32_0;
            'blk_59: {
                if ops::i32_eqz(l325) != 0 {
                    l326 = 1114388i64;
                    l327 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l328 = s_i32_2;
                    ops::i64_store(vm, 0, l328, 0u32, l326)?;
                    ops::i64_store(vm, 0, l328, 8u32, l327)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l328, host)?;
                    l329 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l329, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l329, 4u32)?;
                    'blk_60: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l330 = l7;
                            l331 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l332 = s_i32_0;
                            ops::i32_store(vm, 0, l332, 0u32, ops::i32_add(l332, 16i32))?;
                            ops::i32_store(vm, 0, l332, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l332, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l332, 12u32, 1i32)?;
                            l333 = l332;
                            l334 = l8;
                            l335 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l329, 8u32)?;
                            l336 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l337 = s_i32_0;
                            ops::i32_store(vm, 0, l337, 0u32, l330)?;
                            ops::i32_store8(vm, 0, l337, 4u32, l331)?;
                            ops::i32_store(vm, 0, l337, 8u32, l333)?;
                            ops::i32_store(vm, 0, l337, 12u32, l334)?;
                            ops::i64_store(vm, 0, l337, 16u32, l335)?;
                            ops::i32_store(vm, 0, l337, 24u32, l336)?;
                            l338 = l337;
                            return Ok(l338);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l329, 5u32)?;
                    l325 = s_i32_0;
                } else {
                }
            }
            'blk_61: {
                if ops::i32_eqz(l325) != 0 {
                    l339 = 1114509i64;
                    l340 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l341 = s_i32_2;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l341, 0u32, l339)?;
                    ops::i64_store(vm, 0, l341, 8u32, l340)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l341, host)?;
                    l342 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l342, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l342, 4u32)?;
                    'blk_62: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l343 = l7;
                            l344 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l345 = s_i32_0;
                            ops::i32_store(vm, 0, l345, 0u32, ops::i32_add(l345, 16i32))?;
                            ops::i32_store(vm, 0, l345, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l345, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l345, 12u32, 1i32)?;
                            l346 = l345;
                            l347 = l8;
                            l348 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l342, 8u32)?;
                            l349 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l350 = s_i32_0;
                            ops::i32_store(vm, 0, l350, 0u32, l343)?;
                            ops::i32_store8(vm, 0, l350, 4u32, l344)?;
                            ops::i32_store(vm, 0, l350, 8u32, l346)?;
                            ops::i32_store(vm, 0, l350, 12u32, l347)?;
                            ops::i64_store(vm, 0, l350, 16u32, l348)?;
                            ops::i32_store(vm, 0, l350, 24u32, l349)?;
                            l351 = l350;
                            return Ok(l351);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l342, 5u32)?;
                    l325 = s_i32_0;
                } else {
                }
            }
            'blk_63: {
                if ops::i32_eqz(l325) != 0 {
                    l352 = 1114673i64;
                    l353 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l354 = s_i32_2;
                    ops::i64_store(vm, 0, l354, 0u32, l352)?;
                    ops::i64_store(vm, 0, l354, 8u32, l353)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l7, l13, l354, host)?;
                    l355 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l355, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l355, 4u32)?;
                    'blk_64: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l356 = l7;
                            l357 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l358 = s_i32_0;
                            ops::i32_store(vm, 0, l358, 0u32, ops::i32_add(l358, 16i32))?;
                            ops::i32_store(vm, 0, l358, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l358, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l358, 12u32, 1i32)?;
                            l359 = l358;
                            l360 = l8;
                            l361 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l355, 8u32)?;
                            l362 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l363 = s_i32_0;
                            ops::i32_store(vm, 0, l363, 0u32, l356)?;
                            ops::i32_store8(vm, 0, l363, 4u32, l357)?;
                            ops::i32_store(vm, 0, l363, 8u32, l359)?;
                            ops::i32_store(vm, 0, l363, 12u32, l360)?;
                            ops::i64_store(vm, 0, l363, 16u32, l361)?;
                            ops::i32_store(vm, 0, l363, 24u32, l362)?;
                            l364 = l363;
                            return Ok(l364);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l355, 5u32)?;
                    l325 = s_i32_0;
                } else {
                }
            }
            'blk_65: {
                if l325 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 15usize, l7, l1, l10, l8, 0i32, host)?;
                    l365 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l365, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l365, 4u32)?;
                    'blk_66: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l366 = l7;
                            l367 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l368 = s_i32_0;
                            ops::i32_store(vm, 0, l368, 0u32, ops::i32_add(l368, 16i32))?;
                            ops::i32_store(vm, 0, l368, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l368, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l368, 12u32, 1i32)?;
                            l369 = l368;
                            l370 = l8;
                            l371 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l365, 24u32)?;
                            l372 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                            l373 = s_i32_0;
                            ops::i32_store(vm, 0, l373, 0u32, l366)?;
                            ops::i32_store8(vm, 0, l373, 4u32, l367)?;
                            ops::i32_store(vm, 0, l373, 8u32, l369)?;
                            ops::i32_store(vm, 0, l373, 12u32, l370)?;
                            ops::i64_store(vm, 0, l373, 16u32, l371)?;
                            ops::i32_store(vm, 0, l373, 24u32, l372)?;
                            l374 = l373;
                            return Ok(l374);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l365, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, s_i32_0, 0i64, host)?;
                    l375 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l375, 0u32)?;
                    'blk_67: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l375, 4u32)?;
                            l376 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l376, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l365, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_68: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l376, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l365, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l375, 8u32)?;
                            l377 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l365, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l365, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_69: {
                if ops::i32_eq(l34, 260i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    vm.deduct_1(host)?;
                    'blk_70: {
                        if ops::i32_eq(l34, 6i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l34, 203i32);
                        }
                    }
                }
            }
            vm.deduct_1(host)?;
            'blk_71: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l1, l10, host)?;
                    l378 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l378, 0u32)?;
                    'blk_72: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l378, 4u32)?;
                            l379 = s_i32_0;
                            l380 = l1;
                            l381 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l379, 8u32)?;
                            l382 = s_i64_0;
                            'blk_73: {
                                if ops::i64_le_u(l381, l382) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l380, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l382, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_74: {
                                if s_i32_0 != 0 {
                                    l383 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l380, l381, l382, host)?;
                                    l384 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l385 = s_i32_0;
                                    ops::i32_store8(vm, 0, l385, 0u32, l383)?;
                                    ops::i32_store(vm, 0, l385, 4u32, l384)?;
                                    s_i32_0 = l385;
                                } else {
                                    l386 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l387 = s_i32_0;
                                    ops::i32_store(vm, 0, l387, 0u32, ops::i32_add(l387, 16i32))?;
                                    ops::i32_store(vm, 0, l387, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l387, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l387, 12u32, 1i32)?;
                                    l388 = l387;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l389 = s_i32_0;
                                    ops::i32_store8(vm, 0, l389, 0u32, l386)?;
                                    ops::i32_store(vm, 0, l389, 4u32, l388)?;
                                    s_i32_0 = l389;
                                }
                            }
                            l390 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l390, 0u32)?;
                            'blk_75: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l390, 4u32)?;
                                    l391 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l391, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l379, 8u32)?;
                            l10 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l378, 0u32)?;
                            'blk_76: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l378, 8u32)?;
                                    l392 = s_i32_0;
                                    l393 = l7;
                                    l394 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l395 = s_i32_0;
                                    ops::i32_store(vm, 0, l395, 0u32, ops::i32_add(l395, 16i32))?;
                                    ops::i32_store(vm, 0, l395, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l395, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l395, 12u32, 1i32)?;
                                    l396 = l395;
                                    l397 = l8;
                                    l398 = l10;
                                    l399 = l392;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l400 = s_i32_0;
                                    ops::i32_store(vm, 0, l400, 0u32, l393)?;
                                    ops::i32_store8(vm, 0, l400, 4u32, l394)?;
                                    ops::i32_store(vm, 0, l400, 8u32, l396)?;
                                    ops::i32_store(vm, 0, l400, 12u32, l397)?;
                                    ops::i64_store(vm, 0, l400, 16u32, l398)?;
                                    ops::i32_store(vm, 0, l400, 24u32, l399)?;
                                    l401 = l400;
                                    return Ok(l401);
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l9, l13, host)?;
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_77: {
        if l3 != 0 {
            s_i32_0 = ops::i32_eqz(l11);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_78: {
        if s_i32_0 != 0 {
            l402 = l7;
            l403 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l404 = s_i32_0;
            ops::i32_store(vm, 0, l404, 0u32, ops::i32_add(l404, 16i32))?;
            ops::i32_store(vm, 0, l404, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l404, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l404, 12u32, 1i32)?;
            l405 = l404;
            l406 = l8;
            l407 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 72i32, host)?;
            l408 = s_i32_0;
            ops::i32_store(vm, 0, l408, 0u32, ops::i32_add(l408, 16i32))?;
            ops::i32_store(vm, 0, l408, 4u32, 56i32)?;
            ops::i32_store(vm, 0, l408, 8u32, 56i32)?;
            ops::i32_store(vm, 0, l408, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l408, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l408, 24u32, 2320817473364116512i64)?;
            ops::i64_store(vm, 0, l408, 32u32, 3761948674454745711i64)?;
            ops::i64_store(vm, 0, l408, 40u32, 2334395605573640241i64)?;
            ops::i64_store(vm, 0, l408, 48u32, 7308895112555032419i64)?;
            ops::i64_store(vm, 0, l408, 56u32, 2333783937990074482i64)?;
            ops::i64_store(vm, 0, l408, 64u32, 8389754676633104228i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l408, host)?;
            l409 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l410 = s_i32_0;
            ops::i32_store(vm, 0, l410, 0u32, l402)?;
            ops::i32_store8(vm, 0, l410, 4u32, l403)?;
            ops::i32_store(vm, 0, l410, 8u32, l405)?;
            ops::i32_store(vm, 0, l410, 12u32, l406)?;
            ops::i64_store(vm, 0, l410, 16u32, l407)?;
            ops::i32_store(vm, 0, l410, 24u32, l409)?;
            l411 = l410;
            return Ok(l411);
        } else {
        }
    }
    l412 = l7;
    l413 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l9, host)?;
    l414 = s_i32_0;
    l415 = l8;
    l416 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l417 = s_i32_0;
    ops::i32_store(vm, 0, l417, 0u32, ops::i32_add(l417, 16i32))?;
    ops::i32_store(vm, 0, l417, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l417, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l417, 12u32, 1i32)?;
    l418 = l417;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l419 = s_i32_0;
    ops::i32_store(vm, 0, l419, 0u32, l412)?;
    ops::i32_store8(vm, 0, l419, 4u32, l413)?;
    ops::i32_store(vm, 0, l419, 8u32, l414)?;
    ops::i32_store(vm, 0, l419, 12u32, l415)?;
    ops::i64_store(vm, 0, l419, 16u32, l416)?;
    ops::i32_store(vm, 0, l419, 24u32, l418)?;
    l420 = l419;
    return Ok(l420);
    }

    #[inline(never)]
    pub fn f_a508b4d106af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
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
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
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
    let mut l185: i64 = 0i64;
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
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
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
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store8(vm, 0, l8, 5u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l11 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l12 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, s_i32_1, host)?;
    l13 = 0i64;
    l14 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            l15 = l13;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l16 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l11, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                } else {
                    l27 = 0i64;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            l13 = ops::i64_add(l13, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l30, host)?;
            l31 = s_i32_0;
            l32 = 1114697i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_6;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l34, 1i32, l31, 0i32, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l39 = l14;
                    l40 = 0i32;
                    l41 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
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
                        s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        l50 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l10, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l51 = l14;
                                l52 = 1i32;
                                l53 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l54 = s_i32_0;
                                ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                l55 = l54;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l56 = s_i32_0;
                                ops::i32_store(vm, 0, l56, 0u32, l51)?;
                                ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                                ops::i32_store8(vm, 0, l56, 5u32, l53)?;
                                ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                l57 = l56;
                                return Ok(l57);
                            } else {
                            }
                        }
                        l58 = 0i32;
                        l59 = 0i64;
                        'blk_11: {
                            'blk_12: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_11;
                                }
                                l60 = l59;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                'blk_13: {
                                    if ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l61 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l60, host)?;
                                        l62 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l63 = s_i32_0;
                                        ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                        ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                        s_i32_0 = l63;
                                    } else {
                                        l64 = 0i32;
                                        l65 = 0i64;
                                        l66 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l67 = s_i32_0;
                                        ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                        ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                        l68 = l67;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l69 = s_i32_0;
                                        ops::i32_store8(vm, 0, l69, 0u32, l64)?;
                                        ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                        s_i32_0 = l69;
                                    }
                                }
                                l70 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                                        l71 = s_i32_0;
                                        s_i32_0 = l71;
                                    } else {
                                        break 'blk_11;
                                    }
                                }
                                l72 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l72, l50, host)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l58 = 1i32;
                                        break 'blk_11;
                                    } else {
                                    }
                                }
                                l59 = ops::i64_add(l59, 1i64);
                                continue 'blk_12;
                                break 'blk_12;
                            }
                        }
                        'blk_16: {
                            if ops::i32_eqz(l58) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l50, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l50, host)?;
                            } else {
                            }
                        }
                    }
                    l48 = ops::i32_add(l48, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l73 = 1114697i64;
            l74 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l75 = s_i32_2;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = 1114112i64;
            l77 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_4;
            ops::i64_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l75, 0i32, l78, 1i32, l31, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = l14;
                    l81 = 0i32;
                    l82 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l80)?;
                    ops::i32_store8(vm, 0, l84, 4u32, l81)?;
                    ops::i32_store8(vm, 0, l84, 5u32, l82)?;
                    ops::i32_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    return Ok(l85);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
            l88 = s_i32_0;
            l89 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l89, l88) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                    l90 = s_i32_0;
                    'blk_20: {
                        s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        l91 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l91, l10, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l92 = l14;
                                l93 = 1i32;
                                l94 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l95 = s_i32_0;
                                ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                l96 = l95;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l97 = s_i32_0;
                                ops::i32_store(vm, 0, l97, 0u32, l92)?;
                                ops::i32_store8(vm, 0, l97, 4u32, l93)?;
                                ops::i32_store8(vm, 0, l97, 5u32, l94)?;
                                ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                l98 = l97;
                                return Ok(l98);
                            } else {
                            }
                        }
                        l99 = 0i32;
                        l100 = 0i64;
                        'blk_22: {
                            'blk_23: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l100, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_22;
                                }
                                l101 = l100;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                'blk_24: {
                                    if ops::i64_lt_u(l101, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l102 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l101, host)?;
                                        l103 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l104 = s_i32_0;
                                        ops::i32_store8(vm, 0, l104, 0u32, l102)?;
                                        ops::i32_store(vm, 0, l104, 4u32, l103)?;
                                        s_i32_0 = l104;
                                    } else {
                                        l105 = 0i32;
                                        l106 = 0i64;
                                        l107 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l108 = s_i32_0;
                                        ops::i64_store(vm, 0, l108, 0u32, l106)?;
                                        ops::i64_store(vm, 0, l108, 8u32, l107)?;
                                        l109 = l108;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l110 = s_i32_0;
                                        ops::i32_store8(vm, 0, l110, 0u32, l105)?;
                                        ops::i32_store(vm, 0, l110, 4u32, l109)?;
                                        s_i32_0 = l110;
                                    }
                                }
                                l111 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                                'blk_25: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                                        l112 = s_i32_0;
                                        s_i32_0 = l112;
                                    } else {
                                        break 'blk_22;
                                    }
                                }
                                l113 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l113, l91, host)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        l99 = 1i32;
                                        break 'blk_22;
                                    } else {
                                    }
                                }
                                l100 = ops::i64_add(l100, 1i64);
                                continue 'blk_23;
                                break 'blk_23;
                            }
                        }
                        'blk_27: {
                            if ops::i32_eqz(l99) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l91, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l91, host)?;
                            } else {
                            }
                        }
                    }
                    l89 = ops::i32_add(l89, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            l114 = 1114723i64;
            l115 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_2;
            ops::i64_store(vm, 0, l116, 0u32, l114)?;
            ops::i64_store(vm, 0, l116, 8u32, l115)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l14, l31, l116, host)?;
            l117 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
            vm.deduct_1(host)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l118 = l14;
                    l119 = 0i32;
                    l120 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l117, 12u32)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, l118)?;
                    ops::i32_store8(vm, 0, l122, 4u32, l119)?;
                    ops::i32_store8(vm, 0, l122, 5u32, l120)?;
                    ops::i32_store(vm, 0, l122, 8u32, l121)?;
                    l123 = l122;
                    return Ok(l123);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
            l124 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
            l125 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
            l126 = s_i32_0;
            l127 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l127, l126) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l125, ops::i32_mul(l127, 4i32)), 0u32)?;
                    l128 = s_i32_0;
                    'blk_31: {
                        s_i32_1 = ops::i32_load(vm, 0, l128, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l14, s_i32_1, host)?;
                        l129 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 4u32)?;
                        'blk_32: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l130 = l129;
                                return Ok(l130);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 5u32)?;
                        'blk_33: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l128, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                l131 = s_i32_0;
                                l132 = 0i32;
                                l134 = 0i64;
                                l135 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l136 = s_i32_0;
                                ops::i64_store(vm, 0, l136, 0u32, l134)?;
                                ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                l133 = l136;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l131, host)?;
                                'blk_34: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l131, host)?;
                                        l137 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l137, 0u32)?;
                                        l14 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                l138 = l14;
                                                l139 = 0i32;
                                                l140 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                                l141 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l142 = s_i32_0;
                                                ops::i32_store(vm, 0, l142, 0u32, l138)?;
                                                ops::i32_store8(vm, 0, l142, 4u32, l139)?;
                                                ops::i32_store8(vm, 0, l142, 5u32, l140)?;
                                                ops::i32_store(vm, 0, l142, 8u32, l141)?;
                                                l143 = l142;
                                                return Ok(l143);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_37: {
                                            if s_i32_0 != 0 {
                                                l132 = 1i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                                l144 = 1114112i64;
                                                l145 = 0i64;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l146 = s_i32_2;
                                                ops::i64_store(vm, 0, l146, 0u32, l144)?;
                                                ops::i64_store(vm, 0, l146, 8u32, l145)?;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i64, l146, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                l133 = s_i32_0;
                                            } else {
                                            }
                                        }
                                    } else {
                                        l132 = 1i32;
                                        l133 = l131;
                                    }
                                }
                                'blk_38: {
                                    if l132 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l133, l10, host)?;
                                        'blk_39: {
                                            if s_i32_0 != 0 {
                                                l147 = l14;
                                                l148 = 1i32;
                                                l149 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l150 = s_i32_0;
                                                ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                                                ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                                                l151 = l150;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l152 = s_i32_0;
                                                ops::i32_store(vm, 0, l152, 0u32, l147)?;
                                                ops::i32_store8(vm, 0, l152, 4u32, l148)?;
                                                ops::i32_store8(vm, 0, l152, 5u32, l149)?;
                                                ops::i32_store(vm, 0, l152, 8u32, l151)?;
                                                l153 = l152;
                                                return Ok(l153);
                                            } else {
                                            }
                                        }
                                        l154 = 0i32;
                                        l155 = 0i64;
                                        'blk_40: {
                                            'blk_41: loop {
                                                vm.deduct_1(host)?;
                                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                if ops::i32_eqz(ops::i64_lt_u(l155, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                    break 'blk_40;
                                                }
                                                l156 = l155;
                                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                'blk_42: {
                                                    if ops::i64_lt_u(l156, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l157 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l156, host)?;
                                                        l158 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l159 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l159, 0u32, l157)?;
                                                        ops::i32_store(vm, 0, l159, 4u32, l158)?;
                                                        s_i32_0 = l159;
                                                    } else {
                                                        l160 = 0i32;
                                                        l161 = 0i64;
                                                        l162 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l163 = s_i32_0;
                                                        ops::i64_store(vm, 0, l163, 0u32, l161)?;
                                                        ops::i64_store(vm, 0, l163, 8u32, l162)?;
                                                        l164 = l163;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l165 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l165, 0u32, l160)?;
                                                        ops::i32_store(vm, 0, l165, 4u32, l164)?;
                                                        s_i32_0 = l165;
                                                    }
                                                }
                                                l166 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l166, 0u32)?;
                                                'blk_43: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l166, 4u32)?;
                                                        l167 = s_i32_0;
                                                        s_i32_0 = l167;
                                                    } else {
                                                        break 'blk_40;
                                                    }
                                                }
                                                l168 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l168, l133, host)?;
                                                'blk_44: {
                                                    if s_i32_0 != 0 {
                                                        l154 = 1i32;
                                                        break 'blk_40;
                                                    } else {
                                                    }
                                                }
                                                l155 = ops::i64_add(l155, 1i64);
                                                continue 'blk_41;
                                                break 'blk_41;
                                            }
                                        }
                                        'blk_45: {
                                            if ops::i32_eqz(l154) != 0 {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l133, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l133, host)?;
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
                    l127 = ops::i32_add(l127, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            l169 = l31;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l170 = s_i32_1;
            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
            ops::i32_store(vm, 0, l170, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l170, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l170, 16u32, l169)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l14, l170, host)?;
            l171 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l171, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l171, 4u32)?;
            'blk_46: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l172 = l14;
                    l173 = 0i32;
                    l174 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l171, 12u32)?;
                    l175 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, l172)?;
                    ops::i32_store8(vm, 0, l176, 4u32, l173)?;
                    ops::i32_store8(vm, 0, l176, 5u32, l174)?;
                    ops::i32_store(vm, 0, l176, 8u32, l175)?;
                    l177 = l176;
                    return Ok(l177);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l30, host)?;
            'blk_47: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l171, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l171, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, l30, host)?;
                }
            }
            l178 = s_i32_0;
            l179 = l178;
            s_i32_0 = ops::i32_load(vm, 0, l179, 0u32)?;
            l180 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l179, 4u32)?;
            l181 = s_i32_0;
            l182 = 0i32;
            'blk_48: {
                'blk_49: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l182, l181) != 0 {
                        break 'blk_48;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l180, ops::i32_mul(l182, 4i32)), 0u32)?;
                    l183 = s_i32_0;
                    'blk_50: {
                        l184 = 1114722i64;
                        l185 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l186 = s_i32_2;
                        ops::i64_store(vm, 0, l186, 0u32, l184)?;
                        ops::i64_store(vm, 0, l186, 8u32, l185)?;
                        l187 = 1114112i64;
                        l188 = 0i64;
                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l189 = s_i32_4;
                        ops::i64_store(vm, 0, l189, 0u32, l187)?;
                        ops::i64_store(vm, 0, l189, 8u32, l188)?;
                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l183, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l186, 0i32, l189, 1i32, s_i32_6, host)?;
                        l190 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l190, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l190, 4u32)?;
                        'blk_51: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l191 = l14;
                                l192 = 0i32;
                                l193 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l190, 12u32)?;
                                l194 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l195 = s_i32_0;
                                ops::i32_store(vm, 0, l195, 0u32, l191)?;
                                ops::i32_store8(vm, 0, l195, 4u32, l192)?;
                                ops::i32_store8(vm, 0, l195, 5u32, l193)?;
                                ops::i32_store(vm, 0, l195, 8u32, l194)?;
                                l196 = l195;
                                return Ok(l196);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l190, 8u32)?;
                        l197 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l197, 0u32)?;
                        l198 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l197, 4u32)?;
                        l199 = s_i32_0;
                        l200 = 0i32;
                        'blk_52: {
                            'blk_53: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l200, l199) != 0 {
                                    break 'blk_52;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l198, ops::i32_mul(l200, 4i32)), 0u32)?;
                                l201 = s_i32_0;
                                'blk_54: {
                                    s_i32_0 = ops::i32_load(vm, 0, l201, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l202 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l202, host)?;
                                    'blk_55: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l202, host)?;
                                            l203 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l203, 0u32)?;
                                            l14 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                            'blk_56: {
                                                if s_i32_0 != 0 {
                                                    l204 = l14;
                                                    l205 = 0i32;
                                                    l206 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                    l207 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l208 = s_i32_0;
                                                    ops::i32_store(vm, 0, l208, 0u32, l204)?;
                                                    ops::i32_store8(vm, 0, l208, 4u32, l205)?;
                                                    ops::i32_store8(vm, 0, l208, 5u32, l206)?;
                                                    ops::i32_store(vm, 0, l208, 8u32, l207)?;
                                                    l209 = l208;
                                                    return Ok(l209);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                            'blk_57: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    'blk_58: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                            l210 = 1114112i64;
                                                            l211 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l212 = s_i32_2;
                                                            ops::i64_store(vm, 0, l212, 0u32, l210)?;
                                                            ops::i64_store(vm, 0, l212, 8u32, l211)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i64, l212, host)?;
                                                            l213 = 1114696i64;
                                                            l214 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l215 = s_i32_1;
                                                            ops::i64_store(vm, 0, l215, 0u32, l213)?;
                                                            ops::i64_store(vm, 0, l215, 8u32, l214)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l215, host)?;
                                                            'blk_59: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                                    l216 = 1114112i64;
                                                                    l217 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l218 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l218, 0u32, l216)?;
                                                                    ops::i64_store(vm, 0, l218, 8u32, l217)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 2i64, l218, host)?;
                                                                    l219 = 1114723i64;
                                                                    l220 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l221 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l221, 0u32, l219)?;
                                                                    ops::i64_store(vm, 0, l221, 8u32, l220)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l221, host)?;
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
                                            'blk_60: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l14, l202, host)?;
                                                    l222 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l222, 0u32)?;
                                                    l14 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l222, 4u32)?;
                                                    'blk_61: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l223 = l222;
                                                            return Ok(l223);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l222, 5u32)?;
                                                    'blk_62: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                            l224 = 1114112i64;
                                                            l225 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l226 = s_i32_2;
                                                            ops::i64_store(vm, 0, l226, 0u32, l224)?;
                                                            ops::i64_store(vm, 0, l226, 8u32, l225)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 1i64, l226, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                            l227 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l227, l10, host)?;
                                                            'blk_63: {
                                                                if s_i32_0 != 0 {
                                                                    l228 = l14;
                                                                    l229 = 1i32;
                                                                    l230 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l231 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                                                                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                                                                    l232 = l231;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l233 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l233, 0u32, l228)?;
                                                                    ops::i32_store8(vm, 0, l233, 4u32, l229)?;
                                                                    ops::i32_store8(vm, 0, l233, 5u32, l230)?;
                                                                    ops::i32_store(vm, 0, l233, 8u32, l232)?;
                                                                    l234 = l233;
                                                                    return Ok(l234);
                                                                } else {
                                                                }
                                                            }
                                                            l235 = 0i32;
                                                            l236 = 0i64;
                                                            'blk_64: {
                                                                'blk_65: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l236, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                        break 'blk_64;
                                                                    }
                                                                    l237 = l236;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                                    'blk_66: {
                                                                        if ops::i64_lt_u(l237, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l238 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l237, host)?;
                                                                            l239 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l240 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l240, 0u32, l238)?;
                                                                            ops::i32_store(vm, 0, l240, 4u32, l239)?;
                                                                            s_i32_0 = l240;
                                                                        } else {
                                                                            l241 = 0i32;
                                                                            l242 = 0i64;
                                                                            l243 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                            l244 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l244, 0u32, l242)?;
                                                                            ops::i64_store(vm, 0, l244, 8u32, l243)?;
                                                                            l245 = l244;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l246 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l246, 0u32, l241)?;
                                                                            ops::i32_store(vm, 0, l246, 4u32, l245)?;
                                                                            s_i32_0 = l246;
                                                                        }
                                                                    }
                                                                    l247 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l247, 0u32)?;
                                                                    'blk_67: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l247, 4u32)?;
                                                                            l248 = s_i32_0;
                                                                            s_i32_0 = l248;
                                                                        } else {
                                                                            break 'blk_64;
                                                                        }
                                                                    }
                                                                    l249 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l249, l227, host)?;
                                                                    'blk_68: {
                                                                        if s_i32_0 != 0 {
                                                                            l235 = 1i32;
                                                                            break 'blk_64;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l236 = ops::i64_add(l236, 1i64);
                                                                    continue 'blk_65;
                                                                    break 'blk_65;
                                                                }
                                                            }
                                                            'blk_69: {
                                                                if ops::i32_eqz(l235) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l227, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l227, host)?;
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
                                }
                                l200 = ops::i32_add(l200, 1i32);
                                continue 'blk_53;
                                break 'blk_53;
                            }
                        }
                    }
                    l182 = ops::i32_add(l182, 1i32);
                    continue 'blk_49;
                    break 'blk_49;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l250 = l14;
    l251 = 1i32;
    l252 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l253 = s_i32_0;
    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
    l254 = l253;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l255 = s_i32_0;
    ops::i32_store(vm, 0, l255, 0u32, l250)?;
    ops::i32_store8(vm, 0, l255, 4u32, l251)?;
    ops::i32_store8(vm, 0, l255, 5u32, l252)?;
    ops::i32_store(vm, 0, l255, 8u32, l254)?;
    l256 = l255;
    return Ok(l256);
    }

    #[inline(never)]
    pub fn f_e2e8725c1754(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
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
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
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
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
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
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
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
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l3, host)?;
    l5 = 0i64;
    l6 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            l5 = ops::i64_add(l5, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
            l23 = s_i32_0;
            l24 = 1114697i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l29 = s_i32_6;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l26, 1i32, l23, 0i32, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = l6;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l34)?;
                    ops::i32_store(vm, 0, l36, 12u32, l35)?;
                    l37 = l36;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l40 = s_i32_0;
            l41 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l41, l40) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
                    l42 = s_i32_0;
                    'blk_8: {
                        s_i32_0 = ops::i32_load(vm, 0, l42, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        l43 = s_i32_0;
                        l44 = 0i32;
                        l45 = 0i64;
                        'blk_9: {
                            'blk_10: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l45, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_9;
                                }
                                l46 = l45;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l47 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l46, host)?;
                                        l48 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l49 = s_i32_0;
                                        ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                        ops::i32_store(vm, 0, l49, 4u32, l48)?;
                                        s_i32_0 = l49;
                                    } else {
                                        l50 = 0i32;
                                        l51 = 0i64;
                                        l52 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l53 = s_i32_0;
                                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                                        l54 = l53;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l55 = s_i32_0;
                                        ops::i32_store8(vm, 0, l55, 0u32, l50)?;
                                        ops::i32_store(vm, 0, l55, 4u32, l54)?;
                                        s_i32_0 = l55;
                                    }
                                }
                                l56 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                                        l57 = s_i32_0;
                                        s_i32_0 = l57;
                                    } else {
                                        break 'blk_9;
                                    }
                                }
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l58, l43, host)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                        l44 = 1i32;
                                        break 'blk_9;
                                    } else {
                                    }
                                }
                                l45 = ops::i64_add(l45, 1i64);
                                continue 'blk_10;
                                break 'blk_10;
                            }
                        }
                        'blk_14: {
                            if ops::i32_eqz(l44) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l43, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l43, host)?;
                            } else {
                            }
                        }
                    }
                    l41 = ops::i32_add(l41, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l59 = 1114697i64;
            l60 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l61 = s_i32_2;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l64 = s_i32_4;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l61, 0i32, l64, 1i32, l23, host)?;
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l66 = l6;
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l65, 12u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l66)?;
                    ops::i32_store8(vm, 0, l71, 4u32, l67)?;
                    ops::i32_store(vm, 0, l71, 8u32, l69)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    return Ok(l72);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
            vm.deduct_1(host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l75 = s_i32_0;
            l76 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l76, l75) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l74, ops::i32_mul(l76, 4i32)), 0u32)?;
                    l77 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        l78 = s_i32_0;
                        l79 = 0i32;
                        l80 = 0i64;
                        'blk_19: {
                            'blk_20: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l80, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_19;
                                }
                                l81 = l80;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_21: {
                                    if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l82 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l81, host)?;
                                        l83 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l84 = s_i32_0;
                                        ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                                        ops::i32_store(vm, 0, l84, 4u32, l83)?;
                                        s_i32_0 = l84;
                                    } else {
                                        l85 = 0i32;
                                        l86 = 0i64;
                                        l87 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l88 = s_i32_0;
                                        ops::i64_store(vm, 0, l88, 0u32, l86)?;
                                        ops::i64_store(vm, 0, l88, 8u32, l87)?;
                                        l89 = l88;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l90 = s_i32_0;
                                        ops::i32_store8(vm, 0, l90, 0u32, l85)?;
                                        ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                        s_i32_0 = l90;
                                    }
                                }
                                l91 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                                'blk_22: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                        l92 = s_i32_0;
                                        s_i32_0 = l92;
                                    } else {
                                        break 'blk_19;
                                    }
                                }
                                l93 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l93, l78, host)?;
                                'blk_23: {
                                    if s_i32_0 != 0 {
                                        l79 = 1i32;
                                        break 'blk_19;
                                    } else {
                                    }
                                }
                                l80 = ops::i64_add(l80, 1i64);
                                continue 'blk_20;
                                break 'blk_20;
                            }
                        }
                        'blk_24: {
                            if ops::i32_eqz(l79) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l78, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l78, host)?;
                            } else {
                            }
                        }
                    }
                    l76 = ops::i32_add(l76, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            l94 = 1114723i64;
            l95 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l96 = s_i32_2;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l6, l23, l96, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l98 = l6;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    l101 = l100;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 12u32)?;
                    l102 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l99)?;
                    ops::i32_store(vm, 0, l103, 8u32, l101)?;
                    ops::i32_store(vm, 0, l103, 12u32, l102)?;
                    l104 = l103;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
            l107 = s_i32_0;
            l108 = 0i32;
            'blk_26: {
                'blk_27: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l108, l107) != 0 {
                        break 'blk_26;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l106, ops::i32_mul(l108, 4i32)), 0u32)?;
                    l109 = s_i32_0;
                    'blk_28: {
                        s_i32_1 = ops::i32_load(vm, 0, l109, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, s_i32_1, host)?;
                        l110 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l110, 4u32)?;
                        'blk_29: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l111 = l6;
                                l112 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l113 = s_i32_0;
                                ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                l114 = l113;
                                s_i32_0 = ops::i32_load(vm, 0, l110, 8u32)?;
                                l115 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l116 = s_i32_0;
                                ops::i32_store(vm, 0, l116, 0u32, l111)?;
                                ops::i32_store8(vm, 0, l116, 4u32, l112)?;
                                ops::i32_store(vm, 0, l116, 8u32, l114)?;
                                ops::i32_store(vm, 0, l116, 12u32, l115)?;
                                l117 = l116;
                                return Ok(l117);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l110, 5u32)?;
                        'blk_30: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                l118 = s_i32_0;
                                l119 = 0i32;
                                l121 = 0i64;
                                l122 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l123 = s_i32_0;
                                ops::i64_store(vm, 0, l123, 0u32, l121)?;
                                ops::i64_store(vm, 0, l123, 8u32, l122)?;
                                l120 = l123;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l118, host)?;
                                'blk_31: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l6, l118, host)?;
                                        l124 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                        l6 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l124, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                        'blk_32: {
                                            if s_i32_0 != 0 {
                                                l125 = l6;
                                                l126 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l127 = s_i32_0;
                                                ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                                                ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                                                l128 = l127;
                                                s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                                                l129 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l130 = s_i32_0;
                                                ops::i32_store(vm, 0, l130, 0u32, l125)?;
                                                ops::i32_store8(vm, 0, l130, 4u32, l126)?;
                                                ops::i32_store(vm, 0, l130, 8u32, l128)?;
                                                ops::i32_store(vm, 0, l130, 12u32, l129)?;
                                                l131 = l130;
                                                return Ok(l131);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l124, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                l119 = 1i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                                                l132 = 1114112i64;
                                                l133 = 0i64;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l134 = s_i32_2;
                                                ops::i64_store(vm, 0, l134, 0u32, l132)?;
                                                ops::i64_store(vm, 0, l134, 8u32, l133)?;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, l134, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                l120 = s_i32_0;
                                            } else {
                                            }
                                        }
                                    } else {
                                        l119 = 1i32;
                                        l120 = l118;
                                    }
                                }
                                'blk_35: {
                                    if l119 != 0 {
                                        l135 = 0i32;
                                        l136 = 0i64;
                                        'blk_36: {
                                            'blk_37: loop {
                                                vm.deduct_1(host)?;
                                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                if ops::i32_eqz(ops::i64_lt_u(l136, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                    break 'blk_36;
                                                }
                                                l137 = l136;
                                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                'blk_38: {
                                                    if ops::i64_lt_u(l137, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l138 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l137, host)?;
                                                        l139 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                        l140 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l140, 0u32, l138)?;
                                                        ops::i32_store(vm, 0, l140, 4u32, l139)?;
                                                        s_i32_0 = l140;
                                                    } else {
                                                        l141 = 0i32;
                                                        l142 = 0i64;
                                                        l143 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                        l144 = s_i32_0;
                                                        ops::i64_store(vm, 0, l144, 0u32, l142)?;
                                                        ops::i64_store(vm, 0, l144, 8u32, l143)?;
                                                        l145 = l144;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                        l146 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l146, 0u32, l141)?;
                                                        ops::i32_store(vm, 0, l146, 4u32, l145)?;
                                                        s_i32_0 = l146;
                                                    }
                                                }
                                                l147 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
                                                'blk_39: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
                                                        l148 = s_i32_0;
                                                        s_i32_0 = l148;
                                                    } else {
                                                        break 'blk_36;
                                                    }
                                                }
                                                l149 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l149, l120, host)?;
                                                'blk_40: {
                                                    if s_i32_0 != 0 {
                                                        l135 = 1i32;
                                                        break 'blk_36;
                                                    } else {
                                                    }
                                                }
                                                l136 = ops::i64_add(l136, 1i64);
                                                continue 'blk_37;
                                                break 'blk_37;
                                            }
                                        }
                                        'blk_41: {
                                            if ops::i32_eqz(l135) != 0 {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l120, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l120, host)?;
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
                    l108 = ops::i32_add(l108, 1i32);
                    continue 'blk_27;
                    break 'blk_27;
                }
            }
            l150 = l23;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l151 = s_i32_1;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 16u32, l150)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l6, l151, host)?;
            l152 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l152, 4u32)?;
            'blk_42: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l153 = l6;
                    l154 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    l156 = l155;
                    s_i32_0 = ops::i32_load(vm, 0, l152, 12u32)?;
                    l157 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l158 = s_i32_0;
                    ops::i32_store(vm, 0, l158, 0u32, l153)?;
                    ops::i32_store8(vm, 0, l158, 4u32, l154)?;
                    ops::i32_store(vm, 0, l158, 8u32, l156)?;
                    ops::i32_store(vm, 0, l158, 12u32, l157)?;
                    l159 = l158;
                    return Ok(l159);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l22, host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l152, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l152, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l22, host)?;
                }
            }
            l160 = s_i32_0;
            l161 = l160;
            s_i32_0 = ops::i32_load(vm, 0, l161, 0u32)?;
            l162 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l161, 4u32)?;
            l163 = s_i32_0;
            l164 = 0i32;
            'blk_44: {
                'blk_45: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l164, l163) != 0 {
                        break 'blk_44;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l162, ops::i32_mul(l164, 4i32)), 0u32)?;
                    l165 = s_i32_0;
                    'blk_46: {
                        l166 = 1114722i64;
                        l167 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l168 = s_i32_2;
                        ops::i64_store(vm, 0, l168, 0u32, l166)?;
                        ops::i64_store(vm, 0, l168, 8u32, l167)?;
                        l169 = 1114112i64;
                        l170 = 0i64;
                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l171 = s_i32_4;
                        ops::i64_store(vm, 0, l171, 0u32, l169)?;
                        ops::i64_store(vm, 0, l171, 8u32, l170)?;
                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l165, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l168, 0i32, l171, 1i32, s_i32_6, host)?;
                        l172 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l172, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l172, 4u32)?;
                        'blk_47: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l173 = l6;
                                l174 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l175 = s_i32_0;
                                ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                                ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                                l176 = l175;
                                s_i32_0 = ops::i32_load(vm, 0, l172, 12u32)?;
                                l177 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l178 = s_i32_0;
                                ops::i32_store(vm, 0, l178, 0u32, l173)?;
                                ops::i32_store8(vm, 0, l178, 4u32, l174)?;
                                ops::i32_store(vm, 0, l178, 8u32, l176)?;
                                ops::i32_store(vm, 0, l178, 12u32, l177)?;
                                l179 = l178;
                                return Ok(l179);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l172, 8u32)?;
                        l180 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l180, 0u32)?;
                        l181 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l180, 4u32)?;
                        l182 = s_i32_0;
                        l183 = 0i32;
                        'blk_48: {
                            'blk_49: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l183, l182) != 0 {
                                    break 'blk_48;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l181, ops::i32_mul(l183, 4i32)), 0u32)?;
                                l184 = s_i32_0;
                                'blk_50: {
                                    s_i32_0 = ops::i32_load(vm, 0, l184, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                    l185 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l185, host)?;
                                    'blk_51: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l6, l185, host)?;
                                            l186 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l186, 0u32)?;
                                            l6 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l186, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                            'blk_52: {
                                                if s_i32_0 != 0 {
                                                    l187 = l6;
                                                    l188 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l189 = s_i32_0;
                                                    ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
                                                    ops::i32_store(vm, 0, l189, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l189, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
                                                    l190 = l189;
                                                    s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                    l191 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l192 = s_i32_0;
                                                    ops::i32_store(vm, 0, l192, 0u32, l187)?;
                                                    ops::i32_store8(vm, 0, l192, 4u32, l188)?;
                                                    ops::i32_store(vm, 0, l192, 8u32, l190)?;
                                                    ops::i32_store(vm, 0, l192, 12u32, l191)?;
                                                    l193 = l192;
                                                    return Ok(l193);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l186, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                                            'blk_53: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    'blk_54: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                            l194 = 1114112i64;
                                                            l195 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l196 = s_i32_2;
                                                            ops::i64_store(vm, 0, l196, 0u32, l194)?;
                                                            ops::i64_store(vm, 0, l196, 8u32, l195)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, l196, host)?;
                                                            l197 = 1114696i64;
                                                            l198 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l199 = s_i32_1;
                                                            ops::i64_store(vm, 0, l199, 0u32, l197)?;
                                                            ops::i64_store(vm, 0, l199, 8u32, l198)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, l199, host)?;
                                                            'blk_55: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                                    l200 = 1114112i64;
                                                                    l201 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l202 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                                                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i64, l202, host)?;
                                                                    l203 = 1114723i64;
                                                                    l204 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l205 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l205, 0u32, l203)?;
                                                                    ops::i64_store(vm, 0, l205, 8u32, l204)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, l205, host)?;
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
                                            'blk_56: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, l185, host)?;
                                                    l206 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l206, 0u32)?;
                                                    l6 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l206, 4u32)?;
                                                    'blk_57: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l207 = l6;
                                                            l208 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l209 = s_i32_0;
                                                            ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
                                                            ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
                                                            l210 = l209;
                                                            s_i32_0 = ops::i32_load(vm, 0, l206, 8u32)?;
                                                            l211 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l212 = s_i32_0;
                                                            ops::i32_store(vm, 0, l212, 0u32, l207)?;
                                                            ops::i32_store8(vm, 0, l212, 4u32, l208)?;
                                                            ops::i32_store(vm, 0, l212, 8u32, l210)?;
                                                            ops::i32_store(vm, 0, l212, 12u32, l211)?;
                                                            l213 = l212;
                                                            return Ok(l213);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l206, 5u32)?;
                                                    'blk_58: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l186, 8u32)?;
                                                            l214 = 1114112i64;
                                                            l215 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l216 = s_i32_2;
                                                            ops::i64_store(vm, 0, l216, 0u32, l214)?;
                                                            ops::i64_store(vm, 0, l216, 8u32, l215)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i64, l216, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                            l217 = s_i32_0;
                                                            l218 = 0i32;
                                                            l219 = 0i64;
                                                            'blk_59: {
                                                                'blk_60: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l219, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                        break 'blk_59;
                                                                    }
                                                                    l220 = l219;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                                    'blk_61: {
                                                                        if ops::i64_lt_u(l220, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l221 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l220, host)?;
                                                                            l222 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                            l223 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l223, 0u32, l221)?;
                                                                            ops::i32_store(vm, 0, l223, 4u32, l222)?;
                                                                            s_i32_0 = l223;
                                                                        } else {
                                                                            l224 = 0i32;
                                                                            l225 = 0i64;
                                                                            l226 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                            l227 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l227, 0u32, l225)?;
                                                                            ops::i64_store(vm, 0, l227, 8u32, l226)?;
                                                                            l228 = l227;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                            l229 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l229, 0u32, l224)?;
                                                                            ops::i32_store(vm, 0, l229, 4u32, l228)?;
                                                                            s_i32_0 = l229;
                                                                        }
                                                                    }
                                                                    l230 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l230, 0u32)?;
                                                                    'blk_62: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l230, 4u32)?;
                                                                            l231 = s_i32_0;
                                                                            s_i32_0 = l231;
                                                                        } else {
                                                                            break 'blk_59;
                                                                        }
                                                                    }
                                                                    l232 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l232, l217, host)?;
                                                                    'blk_63: {
                                                                        if s_i32_0 != 0 {
                                                                            l218 = 1i32;
                                                                            break 'blk_59;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l219 = ops::i64_add(l219, 1i64);
                                                                    continue 'blk_60;
                                                                    break 'blk_60;
                                                                }
                                                            }
                                                            'blk_64: {
                                                                if ops::i32_eqz(l218) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l217, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l217, host)?;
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
                                }
                                l183 = ops::i32_add(l183, 1i32);
                                continue 'blk_49;
                                break 'blk_49;
                            }
                        }
                    }
                    l164 = ops::i32_add(l164, 1i32);
                    continue 'blk_45;
                    break 'blk_45;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l233 = l6;
    l234 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l4, host)?;
    l235 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l236 = s_i32_0;
    ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
    ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
    l237 = l236;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l238 = s_i32_0;
    ops::i32_store(vm, 0, l238, 0u32, l233)?;
    ops::i32_store8(vm, 0, l238, 4u32, l234)?;
    ops::i32_store(vm, 0, l238, 8u32, l235)?;
    ops::i32_store(vm, 0, l238, 12u32, l237)?;
    l239 = l238;
    return Ok(l239);
    }

    #[inline(never)]
    pub fn f_43dde9e70384(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_ge_u(l1, 2192i32) != 0 {
            s_i32_0 = ops::i32_le_u(l1, 2242i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            'blk_4: {
                if ops::i32_ne(l1, 2215i32) != 0 {
                    s_i32_0 = ops::i32_ne(l1, 2239i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l3 = s_i32_0;
            return Ok(l3);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_ge_u(l1, 2448i32) != 0 {
            s_i32_0 = ops::i32_le_u(l1, 2585i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_ge_u(l1, 2609i32) != 0 {
            s_i32_0 = ops::i32_le_u(l1, 2679i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_c0c764e47833(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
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
    let mut l73: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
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
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 65i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l9, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l9, 56u32, 7021786319683330141i64)?;
            ops::i32_store8(vm, 0, l9, 64u32, 108i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l10 = s_i32_1;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l10, 16u32, 7954884667833999648i64)?;
            ops::i32_store8(vm, 0, l10, 24u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l3)?;
            ops::i32_store(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    l14 = 1114112i64;
    l15 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_2;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l1, l16, host)?;
    l17 = 1114372i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l19, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l26, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l26, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l26, 48u32, 7809649008907480096i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l20)?;
            ops::i32_store(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    l30 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_lt_u(ops::i64_add(l1, 4i64), l2) != 0 {
            vm.deduct_1(host)?;
            l31 = 1114112i64;
            l32 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_2;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l30, l33, host)?;
            l34 = 1114374i64;
            l35 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_1;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l36, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l38 = 1114376i64;
                    l39 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_1;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l40, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l41 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    l44 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l47, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l47, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l47, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l47, 40u32, 7809649008907480096i64)?;
                    ops::i64_store(vm, 0, l47, 48u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l47, 56u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l47, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l41)?;
                    ops::i32_store(vm, 0, l49, 4u32, l46)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    return Ok(l50);
                } else {
                }
            }
            l51 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
            l52 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
            l53 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l51)?;
            ops::i32_store(vm, 0, l58, 4u32, l55)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l60 = s_i32_0;
    l61 = l30;
    l62 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l61, l2)) != 0 {
                break 'blk_7;
            }
            l63 = 1114112i64;
            l64 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l65 = s_i32_2;
            ops::i64_store(vm, 0, l65, 0u32, l63)?;
            ops::i64_store(vm, 0, l65, 8u32, l64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l61, l65, host)?;
            l66 = s_i32_0;
            l67 = 1114373i64;
            l68 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l69 = s_i32_1;
            ops::i64_store(vm, 0, l69, 0u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l69, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l61 = ops::i64_add(l61, 1i64);
                    l62 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            l70 = 1116351i64;
            l71 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_1;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l72, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l73 = ops::i64_add(l61, 1i64);
                    'blk_11: {
                        if ops::i64_ge_u(l73, l2) != 0 {
                            l74 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                            l76 = l75;
                            l77 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 53i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 37i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 37i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l80, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l80, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l80, 32u32, 8462580829199294752i64)?;
                            ops::i64_store(vm, 0, l80, 40u32, 6566369654500324463i64)?;
                            ops::i32_store8(vm, 0, l80, 48u32, 115i32)?;
                            ops::i32_store8(vm, 0, l80, 49u32, 116i32)?;
                            ops::i32_store8(vm, 0, l80, 50u32, 114i32)?;
                            ops::i32_store8(vm, 0, l80, 51u32, 105i32)?;
                            ops::i32_store8(vm, 0, l80, 52u32, 110i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                            l81 = s_i32_1;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 10i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 10i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l81, 16u32, 8243122689106009447i64)?;
                            ops::i32_store8(vm, 0, l81, 24u32, 97i32)?;
                            ops::i32_store8(vm, 0, l81, 25u32, 108i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l80, l81, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, l74)?;
                            ops::i32_store(vm, 0, l83, 4u32, l79)?;
                            ops::i32_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            return Ok(l84);
                        } else {
                        }
                    }
                    l85 = 1114112i64;
                    l86 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l87 = s_i32_2;
                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l73, l87, host)?;
                    l88 = s_i32_0;
                    l89 = 1114367i64;
                    l90 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l91 = s_i32_1;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l88, l91, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l92 = ops::i64_add(l61, 2i64);
                            'blk_13: {
                                if ops::i64_ge_u(l92, l2) != 0 {
                                    l93 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                    l95 = l94;
                                    l96 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, l95)?;
                                    ops::i64_store(vm, 0, l97, 8u32, l96)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 45i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                    ops::i32_store(vm, 0, l99, 4u32, 29i32)?;
                                    ops::i32_store(vm, 0, l99, 8u32, 29i32)?;
                                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l99, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l99, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l99, 32u32, 6998705354278400869i64)?;
                                    ops::i32_store8(vm, 0, l99, 40u32, 102i32)?;
                                    ops::i32_store8(vm, 0, l99, 41u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l99, 42u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l99, 43u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l99, 44u32, 32i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
                                    l100 = s_i32_1;
                                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                                    ops::i32_store(vm, 0, l100, 4u32, 27i32)?;
                                    ops::i32_store(vm, 0, l100, 8u32, 27i32)?;
                                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l100, 16u32, 2321943373568566084i64)?;
                                    ops::i64_store(vm, 0, l100, 24u32, 7598263560126361193i64)?;
                                    ops::i64_store(vm, 0, l100, 32u32, 7310584008249534318i64)?;
                                    ops::i32_store8(vm, 0, l100, 40u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l100, 41u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l100, 42u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l99, l100, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, l93)?;
                                    ops::i32_store(vm, 0, l102, 4u32, l98)?;
                                    ops::i32_store(vm, 0, l102, 8u32, l101)?;
                                    l103 = l102;
                                    return Ok(l103);
                                } else {
                                }
                            }
                            l104 = 1114112i64;
                            l105 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l106 = s_i32_3;
                            ops::i64_store(vm, 0, l106, 0u32, l104)?;
                            ops::i64_store(vm, 0, l106, 8u32, l105)?;
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l92, l106, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l60, s_i32_1, host)?;
                            l61 = ops::i64_add(l92, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l60, l88, host)?;
                            l61 = ops::i64_add(l73, 1i64);
                        }
                    }
                } else {
                    l107 = 1114367i64;
                    l108 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l109 = s_i32_1;
                    ops::i64_store(vm, 0, l109, 0u32, l107)?;
                    ops::i64_store(vm, 0, l109, 8u32, l108)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l66, l109, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l110 = ops::i64_add(l61, 1i64);
                            'blk_15: {
                                if ops::i64_ge_u(l110, l2) != 0 {
                                    l111 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                    l113 = l112;
                                    l114 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store(vm, 0, l115, 0u32, l113)?;
                                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                    ops::i32_store(vm, 0, l117, 4u32, 33i32)?;
                                    ops::i32_store(vm, 0, l117, 8u32, 33i32)?;
                                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l117, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l117, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l117, 32u32, 7575166106581824357i64)?;
                                    ops::i64_store(vm, 0, l117, 40u32, 7956016061203816558i64)?;
                                    ops::i32_store8(vm, 0, l117, 48u32, 103i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l118 = s_i32_1;
                                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                    ops::i32_store(vm, 0, l118, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l118, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l118, 16u32, 7021786319683330141i64)?;
                                    ops::i32_store8(vm, 0, l118, 24u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l117, l118, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l119 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store(vm, 0, l120, 0u32, l111)?;
                                    ops::i32_store(vm, 0, l120, 4u32, l116)?;
                                    ops::i32_store(vm, 0, l120, 8u32, l119)?;
                                    l121 = l120;
                                    return Ok(l121);
                                } else {
                                }
                            }
                            l122 = 1114112i64;
                            l123 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l124 = s_i32_3;
                            ops::i64_store(vm, 0, l124, 0u32, l122)?;
                            ops::i64_store(vm, 0, l124, 8u32, l123)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l110, l124, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l60, s_i32_1, host)?;
                            l61 = ops::i64_add(l110, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l60, l66, host)?;
                            l61 = ops::i64_add(l61, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_16: {
        if ops::i32_eqz(l62) != 0 {
            l125 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            l127 = l126;
            l128 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, l127)?;
            ops::i64_store(vm, 0, l129, 8u32, l128)?;
            l130 = l129;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l131 = s_i32_0;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l131, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l131, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l131, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l131, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l131, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l131, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l131, host)?;
            l132 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l133 = s_i32_0;
            ops::i32_store(vm, 0, l133, 0u32, l125)?;
            ops::i32_store(vm, 0, l133, 4u32, l130)?;
            ops::i32_store(vm, 0, l133, 8u32, l132)?;
            l134 = l133;
            return Ok(l134);
        } else {
        }
    }
    l135 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l60, host)?;
    l136 = s_i32_0;
    l137 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, l136)?;
    ops::i64_store(vm, 0, l138, 8u32, l137)?;
    l139 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l140 = s_i32_0;
    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
    l141 = l140;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l142 = s_i32_0;
    ops::i32_store(vm, 0, l142, 0u32, l135)?;
    ops::i32_store(vm, 0, l142, 4u32, l139)?;
    ops::i32_store(vm, 0, l142, 8u32, l141)?;
    l143 = l142;
    return Ok(l143);
    }

    #[inline(never)]
    pub fn f_cdc4be7dc6a1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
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
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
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
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l17, host)?;
    l18 = 1114753i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l20, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = 1i32;
            l22 = 0i64;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            l26 = 0i64;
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
            return Ok(l32);
        } else {
        }
    }
    l33 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l33, l2) != 0 {
            l34 = 2i32;
            l35 = 0i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            l39 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 65i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l42, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l42, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l42, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l42, 48u32, 8387498147775930738i64)?;
            ops::i64_store(vm, 0, l42, 56u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l42, 64u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l44 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l44, 0u32, l34)?;
            ops::i32_store(vm, 0, l44, 4u32, l41)?;
            ops::i32_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l33, l48, host)?;
    l49 = s_i32_0;
    l51 = 0i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    l50 = l53;
    l54 = ops::i64_add(l33, 1i64);
    l55 = 1114367i64;
    l56 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_1;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l57, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l58 = 1116351i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l60, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l61 = ops::i64_add(l33, 1i64);
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_ge_u(l61, l2) != 0 {
                    l62 = 2i32;
                    l63 = 0i64;
                    l64 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l70, 32u32, 2336646327311561327i64)?;
                    ops::i64_store(vm, 0, l70, 40u32, 7955925836843939185i64)?;
                    ops::i64_store(vm, 0, l70, 48u32, 2319692690148770848i64)?;
                    ops::i32_store8(vm, 0, l70, 56u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l71, 16u32, 8242558622331006569i64)?;
                    ops::i32_store8(vm, 0, l71, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l71, 25u32, 112i32)?;
                    ops::i32_store8(vm, 0, l71, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l71, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l71, 28u32, 111i32)?;
                    ops::i32_store8(vm, 0, l71, 29u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l70, l71, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, l62)?;
                    ops::i32_store(vm, 0, l73, 4u32, l69)?;
                    ops::i32_store(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    return Ok(l74);
                } else {
                }
            }
            l75 = 1114112i64;
            l76 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l77 = s_i32_2;
            ops::i64_store(vm, 0, l77, 0u32, l75)?;
            ops::i64_store(vm, 0, l77, 8u32, l76)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l61, l77, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l50 = s_i32_0;
            l54 = ops::i64_add(l61, 1i64);
        } else {
            l78 = 1114315i64;
            vm.deduct_1(host)?;
            l79 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l80 = s_i32_1;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l80, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l81 = 1114728i64;
                    l82 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l83 = s_i32_1;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l83, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l84 = 2i32;
                    l85 = 0i64;
                    l86 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    l88 = l87;
                    l89 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    l91 = l90;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                    ops::i32_store(vm, 0, l92, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l92, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l92, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l92, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l92, 32u32, 8386033933479714916i64)?;
                    ops::i64_store(vm, 0, l92, 40u32, 7741533966928801135i64)?;
                    ops::i64_store(vm, 0, l92, 48u32, 7152877766753414757i64)?;
                    ops::i32_store8(vm, 0, l92, 56u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
                    l93 = s_i32_1;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l93, 16u32, 6876549611338675254i64)?;
                    ops::i64_store(vm, 0, l93, 24u32, 8390322045806929252i64)?;
                    ops::i32_store8(vm, 0, l93, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l93, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l93, 34u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l92, l93, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l94 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store(vm, 0, l95, 0u32, l84)?;
                    ops::i32_store(vm, 0, l95, 4u32, l91)?;
                    ops::i32_store(vm, 0, l95, 8u32, l94)?;
                    l96 = l95;
                    return Ok(l96);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l49, host)?;
            l50 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l50, host)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 65i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l105, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l105, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l105, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l105, 40u32, 8389754633415958644i64)?;
            ops::i64_store(vm, 0, l105, 48u32, 4920499687727787552i64)?;
            ops::i64_store(vm, 0, l105, 56u32, 3900226421555882272i64)?;
            ops::i32_store8(vm, 0, l105, 64u32, 52i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l106 = s_i32_1;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l106, 16u32, 7306069423321784369i64)?;
            ops::i64_store(vm, 0, l106, 24u32, 8028075836918883187i64)?;
            ops::i32_store8(vm, 0, l106, 32u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l105, l106, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l107 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            vm.deduct_1(host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, l97)?;
            ops::i32_store(vm, 0, l108, 4u32, l104)?;
            ops::i32_store(vm, 0, l108, 8u32, l107)?;
            l109 = l108;
            return Ok(l109);
        } else {
        }
    }
    l110 = 0i32;
    l111 = l50;
    l112 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, l111)?;
    ops::i64_store(vm, 0, l113, 8u32, l112)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
    l116 = l115;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l117 = s_i32_0;
    ops::i32_store(vm, 0, l117, 0u32, l110)?;
    ops::i32_store(vm, 0, l117, 4u32, l114)?;
    ops::i32_store(vm, 0, l117, 8u32, l116)?;
    l118 = l117;
    return Ok(l118);
    }

    #[inline(never)]
    pub fn f_80606daed8d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_ge_u(l8, 4096i64) != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(l8, l9), host)?;
    l10 = s_i32_0;
    l11 = l0;
    l12 = 0i32;
    l13 = 0i32;
    l14 = 0i32;
    l15 = 0i32;
    l16 = 0i32;
    l17 = 0i32;
    l18 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l19 = s_i32_0;
    l20 = 0i32;
    l21 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l8)) != 0 {
                break 'blk_3;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l21, s_i32_2, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l22, host)?;
            l23 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l23, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l23, 2239i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    l24 = ops::i64_add(l21, 1i64);
                    'blk_7: {
                        if ops::i64_lt_u(l24, l8) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l24, s_i32_2, host)?;
                            l25 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l25, host)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            l21 = ops::i64_add(l24, 1i64);
                        } else {
                            l19 = l23;
                            l20 = 1i32;
                            l21 = l24;
                        }
                    }
                    'blk_8: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_9: {
                if l12 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_10: {
                        if l14 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l17;
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    'blk_12: {
                        if l12 != 0 {
                            s_i32_0 = l13;
                        } else {
                            'blk_13: {
                                if l14 != 0 {
                                    s_i32_0 = 271i32;
                                } else {
                                    s_i32_0 = 261i32;
                                }
                            }
                        }
                    }
                    l26 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l23, l26) != 0 {
                            l12 = 0i32;
                            l14 = 0i32;
                            l15 = 0i32;
                            l16 = 0i32;
                            l17 = 0i32;
                            l18 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                            l19 = l23;
                            l20 = 1i32;
                            l21 = ops::i64_add(l21, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_15: {
                        if l12 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_16: {
                                if l14 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eqz(l18);
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_18: {
                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l22, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            'blk_20: {
                                                if ops::i32_eqz(l17) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_21: {
                                                        if ops::i32_eqz(l20) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_22: {
                                                                if ops::i32_ne(l19, 616i32) != 0 {
                                                                    s_i32_0 = ops::i32_ne(l19, 640i32);
                                                                } else {
                                                                    s_i32_0 = 0i32;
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
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l27 = s_i32_0;
                    'blk_23: {
                        if l27 != 0 {
                            'blk_24: {
                                if l14 != 0 {
                                    'blk_25: {
                                        if ops::i32_eqz(l15) != 0 {
                                            s_i32_0 = ops::i32_eqz(l16);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l11, l22, l2, l26, l28, host)?;
                            l29 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                            l11 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l30 = l29;
                                    return Ok(l30);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l29, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                    'blk_28: {
                                        if l14 != 0 {
                                            l16 = 1i32;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l19 = s_i32_0;
                                    l20 = 1i32;
                                    l21 = ops::i64_add(l21, 1i64);
                                    continue 'blk_4;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    'blk_29: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    l19 = l23;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_30: {
                if ops::i32_eq(l23, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l23, 247i32);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    l19 = l23;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l23, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l23, 250i32);
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 251i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    l19 = l23;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_34: {
                if ops::i32_eq(l23, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    l14 = 1i32;
                    l15 = 0i32;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l1, l21, l8, host)?;
                    l31 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l32 = l1;
                            l33 = ops::i64_add(l21, 1i64);
                            s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                            l34 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l33, l34) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l34, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l35 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l32, l33, l34, host)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                    s_i32_0 = l37;
                                } else {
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
                                    s_i32_0 = l41;
                                }
                            }
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    l43 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l43, host)?;
                                } else {
                                }
                            }
                            l15 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                            l21 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    l19 = l23;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_39: {
                if ops::i32_eq(l23, 260i32) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 1i64), s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l44 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 2i64), s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l45 = s_i32_0;
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 3i64), s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l46 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    'blk_40: {
                        if ops::i32_eq(l44, 262i32) != 0 {
                            s_i32_0 = ops::i32_eq(l45, 280i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l17 = 1i32;
                            'blk_42: {
                                if ops::i32_eq(l44, 640i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_43: {
                                        if ops::i32_eq(l44, 262i32) != 0 {
                                            'blk_44: {
                                                if ops::i32_eq(l45, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_45: {
                                                        if ops::i32_eq(l45, 310i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l46, 640i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                }
                            }
                            l18 = s_i32_0;
                            'blk_46: {
                                if ops::i32_eqz(l18) != 0 {
                                    s_i32_0 = ops::i32_eq(l44, 262i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l1, l21, l8, host)?;
                                    l47 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                                    'blk_48: {
                                        if s_i32_0 != 0 {
                                            l48 = l1;
                                            l49 = ops::i64_add(l21, 1i64);
                                            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
                                            l50 = s_i64_0;
                                            'blk_49: {
                                                if ops::i64_le_u(l49, l50) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                                                    s_i32_0 = ops::i64_le_u(l50, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l51 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l48, l49, l50, host)?;
                                                    l52 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l53 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                                                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                                    s_i32_0 = l53;
                                                } else {
                                                    l54 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l55 = s_i32_0;
                                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                                    l56 = l55;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l57 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l57, 0u32, l54)?;
                                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                                    s_i32_0 = l57;
                                                }
                                            }
                                            l58 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                                    l59 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l59, host)?;
                                                } else {
                                                }
                                            }
                                            l19 = 263i32;
                                            l20 = 1i32;
                                            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
                                            l21 = s_i64_0;
                                            continue 'blk_4;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l19 = l23;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_52: {
                if ops::i32_eq(l23, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l22, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_53: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l11, l22, l2, l20, l19, host)?;
                    l60 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            l61 = l60;
                            return Ok(l61);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_55: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l60, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            l21 = ops::i64_add(l21, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
            vm.deduct_1(host)?;
            l19 = l23;
            l20 = 1i32;
            l21 = ops::i64_add(l21, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l62 = l11;
    l63 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l10, host)?;
    l64 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, l62)?;
    ops::i32_store8(vm, 0, l65, 4u32, l63)?;
    ops::i32_store(vm, 0, l65, 8u32, l64)?;
    l66 = l65;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_921fd9359060(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            l3 = 1i32;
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
            ops::i32_store(vm, 0, l8, 0u32, l2)?;
            ops::i32_store8(vm, 0, l8, 4u32, l3)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l10 = s_i32_0;
    l11 = 1116051i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l13, host)?;
    l14 = 1114729i64;
    l15 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_1;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l16, host)?;
    l17 = 1114712i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l1, host)?;
    l20 = 1114730i64;
    l21 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l22, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l24)?;
            ops::i32_store8(vm, 0, l29, 4u32, l25)?;
            ops::i32_store(vm, 0, l29, 8u32, l27)?;
            ops::i32_store(vm, 0, l29, 12u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l32 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_lt_u(l32, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l31, 0i64, l35, host)?;
            l36 = 1114422i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l38, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l39 = 1114112i64;
                    l40 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_2;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l31, ops::i64_sub(l32, 1i64), l41, host)?;
                    l42 = 1114423i64;
                    l43 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_1;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l44, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l45 = s_i32_0;
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l47 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l49, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l49, 32u32, 8318823020889251897i64)?;
            ops::i64_store(vm, 0, l49, 40u32, 7791338837391581285i64)?;
            ops::i64_store(vm, 0, l49, 48u32, 7309940812554137455i64)?;
            ops::i32_store8(vm, 0, l49, 56u32, 115i32)?;
            ops::i32_store8(vm, 0, l49, 57u32, 112i32)?;
            ops::i32_store8(vm, 0, l49, 58u32, 111i32)?;
            ops::i32_store8(vm, 0, l49, 59u32, 110i32)?;
            ops::i32_store8(vm, 0, l49, 60u32, 115i32)?;
            ops::i32_store8(vm, 0, l49, 61u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l45)?;
            ops::i32_store8(vm, 0, l51, 4u32, l46)?;
            ops::i32_store(vm, 0, l51, 8u32, l48)?;
            ops::i32_store(vm, 0, l51, 12u32, l50)?;
            l52 = l51;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_sub(l32, 2i64), host)?;
    l53 = s_i32_0;
    l54 = 1i64;
    l55 = ops::i64_sub(l32, 1i64);
    vm.deduct_1(host)?;
    l56 = 1i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l54, l55)) != 0 {
                break 'blk_6;
            }
            l57 = 1114112i64;
            l58 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l59 = s_i32_2;
            ops::i64_store(vm, 0, l59, 0u32, l57)?;
            ops::i64_store(vm, 0, l59, 8u32, l58)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l31, l54, l59, host)?;
            l60 = s_i32_0;
            'blk_8: {
                if l56 != 0 {
                    l61 = 1114424i64;
                    l62 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l63 = s_i32_1;
                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l60, l63, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l64 = s_i32_0;
                            l65 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            l67 = l66;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 33i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 33i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l68, 16u32, 8386658464824651349i64)?;
                            ops::i64_store(vm, 0, l68, 24u32, 3545212942387536997i64)?;
                            ops::i64_store(vm, 0, l68, 32u32, 8531350552740175922i64)?;
                            ops::i64_store(vm, 0, l68, 40u32, 7237124211627749989i64)?;
                            ops::i32_store8(vm, 0, l68, 48u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l69 = s_i32_1;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 12i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l69, 16u32, 2337497310896811040i64)?;
                            ops::i32_store8(vm, 0, l69, 24u32, 108i32)?;
                            ops::i32_store8(vm, 0, l69, 25u32, 105i32)?;
                            ops::i32_store8(vm, 0, l69, 26u32, 115i32)?;
                            ops::i32_store8(vm, 0, l69, 27u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l68, l69, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, l64)?;
                            ops::i32_store8(vm, 0, l71, 4u32, l65)?;
                            ops::i32_store(vm, 0, l71, 8u32, l67)?;
                            ops::i32_store(vm, 0, l71, 12u32, l70)?;
                            l72 = l71;
                            return Ok(l72);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l60, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l53, s_i32_1, host)?;
                    l56 = 0i32;
                } else {
                    l73 = 1114424i64;
                    l74 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_1;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l60, l75, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l76 = s_i32_0;
                            l77 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 33i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 33i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l80, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l80, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l80, 32u32, 8031151179397358963i64)?;
                            ops::i64_store(vm, 0, l80, 40u32, 8531350552740175986i64)?;
                            ops::i32_store8(vm, 0, l80, 48u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l81 = s_i32_1;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l81, 16u32, 7306087014282392434i64)?;
                            ops::i64_store(vm, 0, l81, 24u32, 2337497310896811040i64)?;
                            ops::i32_store8(vm, 0, l81, 32u32, 108i32)?;
                            ops::i32_store8(vm, 0, l81, 33u32, 105i32)?;
                            ops::i32_store8(vm, 0, l81, 34u32, 115i32)?;
                            ops::i32_store8(vm, 0, l81, 35u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l80, l81, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, l76)?;
                            ops::i32_store8(vm, 0, l83, 4u32, l77)?;
                            ops::i32_store(vm, 0, l83, 8u32, l79)?;
                            ops::i32_store(vm, 0, l83, 12u32, l82)?;
                            l84 = l83;
                            return Ok(l84);
                        } else {
                        }
                    }
                    l56 = 1i32;
                }
            }
            l54 = ops::i64_add(l54, 1i64);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l85 = s_i32_0;
    l86 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l53, host)?;
    l87 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    l89 = l88;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, l85)?;
    ops::i32_store8(vm, 0, l90, 4u32, l86)?;
    ops::i32_store(vm, 0, l90, 8u32, l87)?;
    ops::i32_store(vm, 0, l90, 12u32, l89)?;
    l91 = l90;
    return Ok(l91);
    }

    #[inline(never)]
    pub fn f_b7287a47fc28(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    l8 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l9)) != 0 {
                break 'blk_2;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l11, s_i32_2, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
            l13 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l13, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l13, 2239i32);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l12, host)?;
                    l14 = ops::i64_add(l11, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l14, l9) != 0 {
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l14, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                            l11 = ops::i64_add(l14, 1i64);
                        } else {
                            l11 = l14;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_7: {
                if ops::i32_eq(l13, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l12, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l12, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l15, host)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l16 = 1114372i64;
                            l17 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l18 = s_i32_1;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            l19 = l18;
                            l20 = l12;
                            l21 = 1114373i64;
                            l22 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_1;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            l24 = l23;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l25 = s_i32_1;
                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                            ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l25, 16u32, l19)?;
                            ops::i32_store(vm, 0, l25, 20u32, l20)?;
                            ops::i32_store(vm, 0, l25, 24u32, l24)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l8, l25, l2, host)?;
                            l26 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l27 = l26;
                                    return Ok(l27);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                            l29 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l29, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                            l11 = ops::i64_add(l11, 1i64);
                                            continue 'blk_3;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                                            l30 = s_i32_0;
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
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l12, host)?;
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l31 = l8;
    l32 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l31)?;
    ops::i32_store8(vm, 0, l34, 4u32, l32)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_f3d2425ae32b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, s_i32_2, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l7, 2239i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l6, host)?;
                    l8 = ops::i64_add(l5, 1i64);
                    'blk_4: {
                        if ops::i64_lt_u(l8, l3) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, s_i32_2, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l5, 2i64), l3);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l10 = 1114367i64;
                                    l11 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l12 = s_i32_1;
                                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l12, host)?;
                                    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l5, 2i64), s_i32_3, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                                    l5 = ops::i64_add(l5, 3i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, l1) != 0 {
                                    l13 = 1114367i64;
                                    l14 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l15 = s_i32_1;
                                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l15, host)?;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l9, host)?;
                            l5 = ops::i64_add(l8, 1i64);
                        } else {
                            l5 = l8;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l6, host)?;
                    l16 = ops::i64_add(l5, 1i64);
                    'blk_9: {
                        if ops::i64_lt_u(l16, l3) != 0 {
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                            l5 = ops::i64_add(l16, 1i64);
                        } else {
                            l5 = l16;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l7, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if l2 != 0 {
                            'blk_12: {
                                if ops::i64_eq(l5, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    'blk_13: {
                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l7, 262i32);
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
                }
            }
            l17 = s_i32_0;
            'blk_14: {
                if l17 != 0 {
                    l18 = 1114367i64;
                    l19 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l20 = s_i32_1;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l20, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l6, host)?;
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l21 = s_i32_0;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_4d1d87f7b5d9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l5, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l15, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l17 = s_i32_0;
    'blk_3: {
        if ops::i32_ge_u(l17, 584i32) != 0 {
            s_i32_0 = ops::i32_le_u(l17, 593i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_5: {
                if ops::i32_eq(l17, 610i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l17, 627i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l17, 638i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l17, 645i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l17, 646i32);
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
    l18 = s_i32_0;
    'blk_9: {
        if ops::i32_eq(l17, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l17, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if ops::i32_eq(l17, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l17, 2240i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_13: {
                                        if ops::i32_eq(l17, 2206i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_14: {
                                                if ops::i32_eq(l17, 2217i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_15: {
                                                        if ops::i32_eq(l17, 2223i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_16: {
                                                                if ops::i32_eq(l17, 2224i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_17: {
                                                                        if ops::i32_eq(l17, 2230i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_18: {
                                                                                if ops::i32_eq(l17, 2199i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_eq(l17, 2200i32);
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
    l19 = s_i32_0;
    'blk_19: {
        if ops::i64_gt_u(l16, 0i64) != 0 {
            'blk_20: {
                if ops::i32_eqz(l18) != 0 {
                    'blk_21: {
                        if ops::i32_eqz(l19) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
                                    'blk_23: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l15, host)?;
                                            'blk_24: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l15, host)?;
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
    l20 = s_i32_0;
    'blk_25: {
        if ops::i32_eqz(l20) != 0 {
            l21 = l12;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l21)?;
            ops::i32_store8(vm, 0, l25, 4u32, l22)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l5, host)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l15, l27, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l3, l4, host)?;
    l30 = s_i32_0;
    l31 = l12;
    l32 = 1i32;
    l33 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l34 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l34, 0u32, l31)?;
    ops::i32_store8(vm, 0, l34, 4u32, l32)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_83da63fdf23a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l4, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l5, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l5, l3) != 0 {
                            l6 = l4;
                            return Ok(l6);
                        } else {
                            l4 = ops::i64_add(l4, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l7 = l2;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_2f8fe88af663(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = 1i64;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l5, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l4, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l5, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l6 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 262i32) != 0 {
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l6, 263i32) != 0 {
                                    l4 = ops::i64_sub(l4, 1i64);
                                    'blk_7: {
                                        if ops::i64_eq(l4, 0i64) != 0 {
                                            l7 = l5;
                                            return Ok(l7);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    l5 = ops::i64_add(l5, 1i64);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = l3;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_4a753edb6153(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, 271i32, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l3, l2) != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l1, 1i64), s_i32_2, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = ops::i64_lt_u(ops::i64_add(l1, 2i64), l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            l12 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l15 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l16 = s_i32_0;
            l17 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 2i64), l3, l2, host)?;
    l20 = s_i64_0;
    'blk_5: {
        if ops::i64_ge_u(ops::i64_add(l20, 1i64), l3) != 0 {
            l21 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l22 = s_i32_0;
            l23 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l21)?;
            ops::i32_store(vm, 0, l24, 4u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    l26 = 1i32;
    l27 = 263i32;
    l28 = ops::i64_add(l20, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store8(vm, 0, l29, 0u32, l26)?;
    ops::i32_store(vm, 0, l29, 4u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_ca2f44c9c36d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, 261i32, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l3, l2) != 0 {
            l4 = 0i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 3usize, l0, ops::i64_add(l1, 2i64), l3, l2, host)?;
    l8 = s_i64_0;
    'blk_2: {
        if ops::i64_ge_u(l8, l3) != 0 {
            l9 = 0i32;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1i32;
    l14 = ops::i64_add(l8, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_435afa3fa411_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            'blk_2: {
                if ops::i32_eqz(l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_ne(l4, 616i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l6 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l6) != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l5, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l16, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l16, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l16, host)?;
                        }
                    }
                }
            }
        }
    }
    l17 = s_i32_0;
    'blk_9: {
        if ops::i32_eqz(l17) != 0 {
            l18 = l13;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l18)?;
            ops::i32_store8(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l2, l5, host)?;
    let __t0 = l13;
    let __t1 = l16;
    let __t2 = s_i32_2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 12usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_435afa3fa411(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_435afa3fa411_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_269ed3315896(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    l6 = 1114697i64;
    l7 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_2;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = 1114112i64;
    l10 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_6;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, 1i32, l8, 1i32, l1, 0i32, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l4;
            l14 = 0i32;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l13)?;
            ops::i32_store8(vm, 0, l17, 4u32, l14)?;
            ops::i32_store8(vm, 0, l17, 5u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l18)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    l25 = s_i32_0;
    l26 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l26, l25) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l24, ops::i32_mul(l26, 4i32)), 0u32)?;
            l27 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l28 = s_i32_0;
                'blk_5: {
                    if l2 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l28, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l29 = l4;
                        l30 = 1i32;
                        l31 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l32 = s_i32_0;
                        ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                        ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                        l33 = l32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store(vm, 0, l34, 0u32, l29)?;
                        ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                        ops::i32_store8(vm, 0, l34, 5u32, l31)?;
                        ops::i32_store(vm, 0, l34, 8u32, l33)?;
                        l35 = l34;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l36 = s_i32_0;
                        ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                        ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                        l37 = l36;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l38 = s_i32_0;
                        ops::i32_store(vm, 0, l38, 0u32, l35)?;
                        ops::i32_store(vm, 0, l38, 4u32, l37)?;
                        l39 = l38;
                        return Ok(l39);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l28, host)?;
            }
            l26 = ops::i32_add(l26, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l40 = 1114697i64;
    l41 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_2;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    l43 = 1114112i64;
    l44 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l45 = s_i32_4;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, 1i32, l42, 0i32, l45, 1i32, l1, host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l47 = l4;
            l48 = 0i32;
            l49 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l46, 12u32)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l47)?;
            ops::i32_store8(vm, 0, l51, 4u32, l48)?;
            ops::i32_store8(vm, 0, l51, 5u32, l49)?;
            ops::i32_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l52)?;
            ops::i32_store(vm, 0, l55, 4u32, l54)?;
            l56 = l55;
            return Ok(l56);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
    l59 = s_i32_0;
    l60 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l60, l59) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l58, ops::i32_mul(l60, 4i32)), 0u32)?;
            l61 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l62 = s_i32_0;
                'blk_11: {
                    if l2 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l62, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_12: {
                    if s_i32_0 != 0 {
                        l63 = l4;
                        l64 = 1i32;
                        l65 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l66 = s_i32_0;
                        ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                        ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                        l67 = l66;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l68 = s_i32_0;
                        ops::i32_store(vm, 0, l68, 0u32, l63)?;
                        ops::i32_store8(vm, 0, l68, 4u32, l64)?;
                        ops::i32_store8(vm, 0, l68, 5u32, l65)?;
                        ops::i32_store(vm, 0, l68, 8u32, l67)?;
                        l69 = l68;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l70 = s_i32_0;
                        ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                        ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                        l71 = l70;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l72 = s_i32_0;
                        ops::i32_store(vm, 0, l72, 0u32, l69)?;
                        ops::i32_store(vm, 0, l72, 4u32, l71)?;
                        l73 = l72;
                        return Ok(l73);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l62, host)?;
            }
            l60 = ops::i32_add(l60, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l74 = l4;
    l75 = 1i32;
    l76 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, l74)?;
    ops::i32_store8(vm, 0, l79, 4u32, l75)?;
    ops::i32_store8(vm, 0, l79, 5u32, l76)?;
    ops::i32_store(vm, 0, l79, 8u32, l78)?;
    l80 = l79;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l81 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l80)?;
    ops::i32_store(vm, 0, l82, 4u32, l81)?;
    l83 = l82;
    return Ok(l83);
    }

    #[inline(never)]
    pub fn f_5b6ec500f6f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    l6 = 1114723i64;
    l7 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_2;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, l1, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l4;
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l10)?;
            ops::i32_store8(vm, 0, l14, 4u32, l11)?;
            ops::i32_store8(vm, 0, l14, 5u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_4: {
                s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l26 = l25;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                        ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                        l28 = l27;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l29 = s_i32_0;
                        ops::i32_store(vm, 0, l29, 0u32, l26)?;
                        ops::i32_store(vm, 0, l29, 4u32, l28)?;
                        l30 = l29;
                        return Ok(l30);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                l31 = s_i32_0;
                l32 = 0i32;
                l34 = 0i64;
                l35 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l36 = s_i32_0;
                ops::i64_store(vm, 0, l36, 0u32, l34)?;
                ops::i64_store(vm, 0, l36, 8u32, l35)?;
                l33 = l36;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l31, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l31, host)?;
                        l37 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l38 = l4;
                                l39 = 0i32;
                                l40 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                                l41 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l42 = s_i32_0;
                                ops::i32_store(vm, 0, l42, 0u32, l38)?;
                                ops::i32_store8(vm, 0, l42, 4u32, l39)?;
                                ops::i32_store8(vm, 0, l42, 5u32, l40)?;
                                ops::i32_store(vm, 0, l42, 8u32, l41)?;
                                l43 = l42;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l44 = s_i32_0;
                                ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                l45 = l44;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l46 = s_i32_0;
                                ops::i32_store(vm, 0, l46, 0u32, l43)?;
                                ops::i32_store(vm, 0, l46, 4u32, l45)?;
                                l47 = l46;
                                return Ok(l47);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l32 = 1i32;
                                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                                l48 = 1114112i64;
                                l49 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l50 = s_i32_2;
                                ops::i64_store(vm, 0, l50, 0u32, l48)?;
                                ops::i64_store(vm, 0, l50, 8u32, l49)?;
                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, l50, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                l33 = s_i32_0;
                            } else {
                            }
                        }
                    } else {
                        l32 = 1i32;
                        l33 = l31;
                    }
                }
                'blk_11: {
                    if l32 != 0 {
                        'blk_12: {
                            if l2 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l33, l3, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_13: {
                            if s_i32_0 != 0 {
                                l51 = l4;
                                l52 = 1i32;
                                l53 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l54 = s_i32_0;
                                ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                l55 = l54;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l56 = s_i32_0;
                                ops::i32_store(vm, 0, l56, 0u32, l51)?;
                                ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                                ops::i32_store8(vm, 0, l56, 5u32, l53)?;
                                ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                l57 = l56;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l58 = s_i32_0;
                                ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                l59 = l58;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l60 = s_i32_0;
                                ops::i32_store(vm, 0, l60, 0u32, l57)?;
                                ops::i32_store(vm, 0, l60, 4u32, l59)?;
                                l61 = l60;
                                return Ok(l61);
                            } else {
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l5, l33, host)?;
                    } else {
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l62 = l4;
    l63 = 1i32;
    l64 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, l62)?;
    ops::i32_store8(vm, 0, l67, 4u32, l63)?;
    ops::i32_store8(vm, 0, l67, 5u32, l64)?;
    ops::i32_store(vm, 0, l67, 8u32, l66)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l5, host)?;
    l69 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l68)?;
    ops::i32_store(vm, 0, l70, 4u32, l69)?;
    l71 = l70;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_9bdb6ea79e7a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l6 = s_i32_0;
    l7 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l5;
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l10)?;
            ops::i32_store8(vm, 0, l14, 4u32, l11)?;
            ops::i32_store8(vm, 0, l14, 5u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
        }
    }
    l20 = s_i32_0;
    l21 = l20;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_5: {
                l26 = 1114722i64;
                l27 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l28 = s_i32_2;
                ops::i64_store(vm, 0, l28, 0u32, l26)?;
                ops::i64_store(vm, 0, l28, 8u32, l27)?;
                l29 = 1114112i64;
                l30 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l31 = s_i32_4;
                ops::i64_store(vm, 0, l31, 0u32, l29)?;
                ops::i64_store(vm, 0, l31, 8u32, l30)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l25, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, 1i32, l28, 0i32, l31, 1i32, s_i32_6, host)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l33 = l5;
                        l34 = 0i32;
                        l35 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                        l36 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, l33)?;
                        ops::i32_store8(vm, 0, l37, 4u32, l34)?;
                        ops::i32_store8(vm, 0, l37, 5u32, l35)?;
                        ops::i32_store(vm, 0, l37, 8u32, l36)?;
                        l38 = l37;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                        ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                        l40 = l39;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, l38)?;
                        ops::i32_store(vm, 0, l41, 4u32, l40)?;
                        l42 = l41;
                        return Ok(l42);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                l43 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                l45 = s_i32_0;
                l46 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l46, l45) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l44, ops::i32_mul(l46, 4i32)), 0u32)?;
                        l47 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l48 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l48, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l48, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l50 = l5;
                                    l51 = 0i32;
                                    l52 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, l50)?;
                                    ops::i32_store8(vm, 0, l54, 4u32, l51)?;
                                    ops::i32_store8(vm, 0, l54, 5u32, l52)?;
                                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                                    l55 = l54;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                    l57 = l56;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, l55)?;
                                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                                    l59 = l58;
                                    return Ok(l59);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l60 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                                    'blk_13: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                            l61 = 1114112i64;
                                            l62 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l63 = s_i32_2;
                                            ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                            ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l60, 0i64, l63, host)?;
                                            l64 = 1114696i64;
                                            l65 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l66 = s_i32_1;
                                            ops::i64_store(vm, 0, l66, 0u32, l64)?;
                                            ops::i64_store(vm, 0, l66, 8u32, l65)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l66, host)?;
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l67 = 1114112i64;
                                                    l68 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l69 = s_i32_2;
                                                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                                                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l60, 2i64, l69, host)?;
                                                    l70 = 1114723i64;
                                                    l71 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l72 = s_i32_1;
                                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l72, host)?;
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
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, l48, host)?;
                            l73 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
                            'blk_16: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l74 = l73;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l75 = s_i32_0;
                                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                                    l76 = l75;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l77 = s_i32_0;
                                    ops::i32_store(vm, 0, l77, 0u32, l74)?;
                                    ops::i32_store(vm, 0, l77, 4u32, l76)?;
                                    l78 = l77;
                                    return Ok(l78);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 5u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l79 = 1114112i64;
                                    l80 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l81 = s_i32_2;
                                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l60, 1i64, l81, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    l82 = s_i32_0;
                                    'blk_18: {
                                        if l3 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l82, l4, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l83 = l5;
                                            l84 = 1i32;
                                            l85 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l86 = s_i32_0;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                            l87 = l86;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l88 = s_i32_0;
                                            ops::i32_store(vm, 0, l88, 0u32, l83)?;
                                            ops::i32_store8(vm, 0, l88, 4u32, l84)?;
                                            ops::i32_store8(vm, 0, l88, 5u32, l85)?;
                                            ops::i32_store(vm, 0, l88, 8u32, l87)?;
                                            l89 = l88;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l90 = s_i32_0;
                                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                            l91 = l90;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l92 = s_i32_0;
                                            ops::i32_store(vm, 0, l92, 0u32, l89)?;
                                            ops::i32_store(vm, 0, l92, 4u32, l91)?;
                                            l93 = l92;
                                            return Ok(l93);
                                        } else {
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l6, l82, host)?;
                                } else {
                                }
                            }
                        }
                        l46 = ops::i32_add(l46, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l94 = l5;
    l95 = 1i32;
    l96 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    l98 = l97;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, l94)?;
    ops::i32_store8(vm, 0, l99, 4u32, l95)?;
    ops::i32_store8(vm, 0, l99, 5u32, l96)?;
    ops::i32_store(vm, 0, l99, 8u32, l98)?;
    l100 = l99;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l6, host)?;
    l101 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, l100)?;
    ops::i32_store(vm, 0, l102, 4u32, l101)?;
    l103 = l102;
    return Ok(l103);
    }

    #[inline(never)]
    pub fn f_5854868cae17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l4)?;
            ops::i32_store8(vm, 0, l11, 4u32, l5)?;
            ops::i32_store8(vm, 0, l11, 5u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l3, host)?;
    l13 = s_i32_0;
    l14 = l0;
    l15 = 1114723i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    l19 = 1114683i64;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    l23 = 1114726i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 16u32, l18)?;
    ops::i32_store(vm, 0, l27, 20u32, l22)?;
    ops::i32_store(vm, 0, l27, 24u32, l26)?;
    l28 = l27;
    l29 = l28;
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
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l14, l1, l33, host)?;
                l34 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l35 = l14;
                        l36 = 2i32;
                        l37 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
                        l38 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                        ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                        l40 = l39;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, l35)?;
                        ops::i32_store8(vm, 0, l41, 4u32, l36)?;
                        ops::i32_store8(vm, 0, l41, 5u32, l37)?;
                        ops::i32_store(vm, 0, l41, 8u32, l38)?;
                        ops::i32_store(vm, 0, l41, 12u32, l40)?;
                        l42 = l41;
                        return Ok(l42);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                l43 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                l45 = s_i32_0;
                l46 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l46, l45) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l44, ops::i32_mul(l46, 4i32)), 0u32)?;
                        l47 = s_i32_0;
                        'blk_8: {
                            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, s_i32_1, host)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l49 = l14;
                                    l50 = 2i32;
                                    l51 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                    l54 = l53;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, l49)?;
                                    ops::i32_store8(vm, 0, l55, 4u32, l50)?;
                                    ops::i32_store8(vm, 0, l55, 5u32, l51)?;
                                    ops::i32_store(vm, 0, l55, 8u32, l52)?;
                                    ops::i32_store(vm, 0, l55, 12u32, l54)?;
                                    l56 = l55;
                                    return Ok(l56);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                            l57 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l57, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, l57, l13, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_5854868cae17(vm, dispatch, g_map, c_map, l14, s_i32_1, l13, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                }
                            }
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l59 = l58;
                                    return Ok(l59);
                                } else {
                                }
                            }
                        }
                        l46 = ops::i32_add(l46, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l32 = ops::i32_add(l32, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l60 = l14;
    l61 = 0i32;
    l62 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, l60)?;
    ops::i32_store8(vm, 0, l67, 4u32, l61)?;
    ops::i32_store8(vm, 0, l67, 5u32, l62)?;
    ops::i32_store(vm, 0, l67, 8u32, l64)?;
    ops::i32_store(vm, 0, l67, 12u32, l66)?;
    l68 = l67;
    return Ok(l68);
    }

    #[inline(never)]
    pub fn f_017b432a0e82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l10, host)?;
            l11 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l11, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l11, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l12 = ops::i64_add(l9, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l12, l8) != 0 {
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l12, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l12, 1i64);
                        } else {
                            l9 = l12;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l11, 203i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l11, 6i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    'blk_8: {
                        if ops::i32_eq(l11, 203i32) != 0 {
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
                        }
                    }
                    l13 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_9;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l14 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l14, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, l13) != 0 {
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
            'blk_12: {
                if ops::i32_eq(l11, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_13;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
                            l16 = s_i32_0;
                            'blk_15: {
                                if ops::i32_eq(l16, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l16, 2239i32);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l15, host)?;
                                    l17 = ops::i64_add(l9, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l17, l8) != 0 {
                                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l17, s_i32_3, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                                            l9 = ops::i64_add(l17, 1i64);
                                        } else {
                                            l9 = l17;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l15, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            'blk_18: {
                                if ops::i32_eq(l16, 271i32) != 0 {
                                    break 'blk_13;
                                } else {
                                }
                            }
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_19: {
                if ops::i32_ne(l11, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l5, l10, s_i32_2, l6, l3, l4, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l19 = l5;
                                    l20 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                    l22 = s_i32_0;
                                    ops::i32_store(vm, 0, l22, 0u32, l19)?;
                                    ops::i32_store8(vm, 0, l22, 4u32, l20)?;
                                    ops::i32_store(vm, 0, l22, 8u32, l21)?;
                                    l23 = l22;
                                    return Ok(l23);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l18, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_23: {
                        if ops::i32_eq(l11, 1927i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l11, 260i32);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_25: {
                                if ops::i32_eq(l11, 1928i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l11, 261i32);
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i64_gt_u(l6, 0i64);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l6 = ops::i64_sub(l6, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l10, host)?;
            l24 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_28: {
                if ops::i32_ne(l24, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l24, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l5, l10, s_i32_2, l6, l3, l4, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l26 = l5;
                                    l27 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, l26)?;
                                    ops::i32_store8(vm, 0, l29, 4u32, l27)?;
                                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    return Ok(l30);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l31, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 14usize, l5, l10, l31, l6, l3, l4, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                    'blk_33: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l32, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l31, s_i32_1, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l31, s_i32_1, host)?;
                } else {
                    vm.deduct_1(host)?;
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l5, l10, l31, l6, l3, l4, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            l35 = l5;
                            l36 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                            l37 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, l35)?;
                            ops::i32_store8(vm, 0, l38, 4u32, l36)?;
                            ops::i32_store(vm, 0, l38, 8u32, l37)?;
                            l39 = l38;
                            return Ok(l39);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l34, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l40 = l5;
    l41 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    l42 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, l40)?;
    ops::i32_store8(vm, 0, l43, 4u32, l41)?;
    ops::i32_store(vm, 0, l43, 8u32, l42)?;
    l44 = l43;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_9a30be9d1c9f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l9, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l12;
            l14 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l13)?;
            ops::i32_store8(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l19 = l12;
            l20 = 1i32;
            l21 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l19)?;
            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, l18, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l24, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l9, l25, l1, host)?;
    l26 = s_i32_0;
    l27 = l12;
    l28 = 1i32;
    l29 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l27)?;
    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
    ops::i32_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_04f3ae870579_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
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
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l2, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l16 = s_i32_0;
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l16, 0i64, l19, host)?;
    l20 = s_i32_0;
    l21 = 1116039i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l23, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l16, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l25 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l25)?;
                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                } else {
                }
            }
            l31 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l31)?;
            ops::i32_store(vm, 0, l35, 4u32, l32)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l1, l20, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l38 = 1i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l38)?;
                    ops::i32_store(vm, 0, l42, 4u32, l40)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l37, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, s_i32_1, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                            l47 = l46;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                            l48 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, l45)?;
                            ops::i32_store(vm, 0, l49, 4u32, l47)?;
                            ops::i32_store(vm, 0, l49, 8u32, l48)?;
                            l50 = l49;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                        } else {
                        }
                    }
                    l51 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, l51)?;
                    ops::i32_store(vm, 0, l55, 4u32, l52)?;
                    ops::i32_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l56));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l1, l20, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l58 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = ops::i32_load(vm, 0, l57, 12u32)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l58)?;
            ops::i32_store(vm, 0, l62, 4u32, l60)?;
            ops::i32_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
    l64 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l64, s_i32_1, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l16, host)?;
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l66 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l66)?;
                    ops::i32_store(vm, 0, l70, 4u32, l68)?;
                    ops::i32_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l71));
                } else {
                }
            }
            l72 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, l72)?;
            ops::i32_store(vm, 0, l76, 4u32, l73)?;
            ops::i32_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l77));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l1, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l79 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            s_i32_0 = ops::i32_load(vm, 0, l78, 12u32)?;
            l82 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, l79)?;
            ops::i32_store(vm, 0, l83, 4u32, l81)?;
            ops::i32_store(vm, 0, l83, 8u32, l82)?;
            l84 = l83;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l84));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_14: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 69i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 53i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 53i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l85, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l85, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l85, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l85, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l85, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l85, 56u32, 7310595060052031860i64)?;
            ops::i32_store8(vm, 0, l85, 64u32, 109i32)?;
            ops::i32_store8(vm, 0, l85, 65u32, 32i32)?;
            ops::i32_store8(vm, 0, l85, 66u32, 103i32)?;
            ops::i32_store8(vm, 0, l85, 67u32, 114i32)?;
            ops::i32_store8(vm, 0, l85, 68u32, 97i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
            l86 = s_i32_1;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l86, 16u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l86, 24u32, 104i32)?;
            ops::i32_store8(vm, 0, l86, 25u32, 111i32)?;
            ops::i32_store8(vm, 0, l86, 26u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l85, l86, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t0);
        } else {
        }
    }
    l87 = 0i32;
    l88 = l64;
    s_i32_0 = ops::i32_load(vm, 0, l88, 0u32)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
    l90 = s_i32_0;
    l91 = 0i32;
    'blk_15: {
        'blk_16: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l91, l90) != 0 {
                break 'blk_15;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l89, ops::i32_mul(l91, 4i32)), 0u32)?;
            l92 = s_i32_0;
            'blk_17: {
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l92, s_i32_1, host)?;
                'blk_18: {
                    if s_i32_0 != 0 {
                        l87 = 1i32;
                    } else {
                    }
                }
            }
            l91 = ops::i32_add(l91, 1i32);
            continue 'blk_16;
            break 'blk_16;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    l93 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
    l95 = l96;
    'blk_19: {
        if l87 != 0 {
            l97 = 1116039i64;
            l98 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_2;
            ops::i64_store(vm, 0, l99, 0u32, l97)?;
            ops::i64_store(vm, 0, l99, 8u32, l98)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l1, l64, l99, host)?;
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 4u32)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l101 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    l103 = l102;
                    s_i32_0 = ops::i32_load(vm, 0, l100, 12u32)?;
                    l104 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, l101)?;
                    ops::i32_store(vm, 0, l105, 4u32, l103)?;
                    ops::i32_store(vm, 0, l105, 8u32, l104)?;
                    l106 = l105;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l106));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l100, 8u32)?;
            l93 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
            'blk_21: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l1, host)?;
                    l107 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l108 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                            l110 = l109;
                            s_i32_0 = ops::i32_load(vm, 0, l107, 12u32)?;
                            l111 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, l108)?;
                            ops::i32_store(vm, 0, l112, 4u32, l110)?;
                            ops::i32_store(vm, 0, l112, 8u32, l111)?;
                            l113 = l112;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l113));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                    l95 = s_i32_0;
                    l114 = 1116039i64;
                    l115 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l116 = s_i32_3;
                    ops::i64_store(vm, 0, l116, 0u32, l114)?;
                    ops::i64_store(vm, 0, l116, 8u32, l115)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l95, l64, l116, host)?;
                    l117 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l118 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            l120 = l119;
                            s_i32_0 = ops::i32_load(vm, 0, l117, 12u32)?;
                            l121 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store(vm, 0, l122, 0u32, l118)?;
                            ops::i32_store(vm, 0, l122, 4u32, l120)?;
                            ops::i32_store(vm, 0, l122, 8u32, l121)?;
                            l123 = l122;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l123));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
                    l93 = s_i32_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
    'blk_24: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_4 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l124 = s_i32_6;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 21usize, l1, l16, 0i64, 0i32, s_i32_4, 0i64, l124, host)?;
            l125 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l126 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                    l128 = l127;
                    s_i32_0 = ops::i32_load(vm, 0, l125, 24u32)?;
                    l129 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l130 = s_i32_0;
                    ops::i32_store(vm, 0, l130, 0u32, l126)?;
                    ops::i32_store(vm, 0, l130, 4u32, l128)?;
                    ops::i32_store(vm, 0, l130, 8u32, l129)?;
                    l131 = l130;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l131));
                } else {
                }
            }
            l132 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l133 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            l135 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, l132)?;
            ops::i32_store(vm, 0, l136, 4u32, l133)?;
            ops::i32_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l1, l16, l93, l95, host)?;
    l138 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l138, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l138, 4u32)?;
    'blk_26: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l139 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            vm.deduct_1(host)?;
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
    s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
    l145 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l145, 4u32)?;
    l146 = ops::i64_extend_i32_u(s_i32_0);
    'blk_27: {
        if ops::i64_ge_u(l146, 2i64) != 0 {
            vm.deduct_1(host)?;
            l147 = 1114112i64;
            l148 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l149 = s_i32_2;
            ops::i64_store(vm, 0, l149, 0u32, l147)?;
            ops::i64_store(vm, 0, l149, 8u32, l148)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l145, 0i64, l149, host)?;
            l150 = 1116039i64;
            l151 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l152 = s_i32_1;
            ops::i64_store(vm, 0, l152, 0u32, l150)?;
            ops::i64_store(vm, 0, l152, 8u32, l151)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l152, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l153 = 1114112i64;
                    l154 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l155 = s_i32_2;
                    ops::i64_store(vm, 0, l155, 0u32, l153)?;
                    ops::i64_store(vm, 0, l155, 8u32, l154)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l145, ops::i64_sub(l146, 1i64), l155, host)?;
                    l156 = 1116040i64;
                    l157 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l158 = s_i32_1;
                    ops::i64_store(vm, 0, l158, 0u32, l156)?;
                    ops::i64_store(vm, 0, l158, 8u32, l157)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l158, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_29: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = 1i32;
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l145, host)?;
        }
    }
    l159 = s_i32_0;
    'blk_30: {
        if ops::i32_eqz(l159) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 69i32, host)?;
            l160 = s_i32_0;
            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
            ops::i32_store(vm, 0, l160, 4u32, 53i32)?;
            ops::i32_store(vm, 0, l160, 8u32, 53i32)?;
            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l160, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l160, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l160, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l160, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l160, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l160, 56u32, 8030604369593581911i64)?;
            ops::i32_store8(vm, 0, l160, 64u32, 103i32)?;
            ops::i32_store8(vm, 0, l160, 65u32, 114i32)?;
            ops::i32_store8(vm, 0, l160, 66u32, 97i32)?;
            ops::i32_store8(vm, 0, l160, 67u32, 109i32)?;
            ops::i32_store8(vm, 0, l160, 68u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
            l161 = s_i32_1;
            ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
            ops::i32_store(vm, 0, l161, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l161, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l161, 16u32, 3977304304081126440i64)?;
            ops::i64_store(vm, 0, l161, 24u32, 3618977790743031342i64)?;
            ops::i32_store8(vm, 0, l161, 32u32, 56i32)?;
            ops::i32_store8(vm, 0, l161, 33u32, 41i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l160, l161, host)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l145, host)?;
    l162 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l162, 4u32)?;
    'blk_31: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l163 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l164 = s_i32_0;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            l165 = l164;
            s_i32_0 = ops::i32_load(vm, 0, l162, 8u32)?;
            l166 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, l163)?;
            ops::i32_store(vm, 0, l167, 4u32, l165)?;
            ops::i32_store(vm, 0, l167, 8u32, l166)?;
            l168 = l167;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l168));
        } else {
        }
    }
    l169 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l162, 8u32)?;
    l170 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l171 = s_i32_0;
    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
    l172 = l171;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l173 = s_i32_0;
    ops::i32_store(vm, 0, l173, 0u32, l169)?;
    ops::i32_store(vm, 0, l173, 4u32, l170)?;
    ops::i32_store(vm, 0, l173, 8u32, l172)?;
    l174 = l173;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l174));
    }

    #[inline(never)]
    pub fn f_04f3ae870579(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_04f3ae870579_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_63a6491eeea5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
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
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2319414496527074336i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l9, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l9, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l9, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l13, l2) != 0 {
            l14 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 3328220813058065440i64)?;
            ops::i64_store(vm, 0, l20, 32u32, 2319695971503785006i64)?;
            ops::i64_store(vm, 0, l20, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l20, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l20, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l20, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l20, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l14)?;
            ops::i32_store(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l24, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            l25 = 1i64;
            l13 = ops::i64_add(l13, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i64_lt_u(l13, l2) != 0 {
                            s_i32_0 = ops::i64_gt_u(l25, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l26 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eq(l26, 255i32) != 0 {
                            l13 = ops::i64_add(l13, 2i64);
                        } else {
                            'blk_9: {
                                if ops::i32_eq(l26, 262i32) != 0 {
                                    l25 = ops::i64_add(l25, 1i64);
                                } else {
                                    'blk_10: {
                                        if ops::i32_eq(l26, 263i32) != 0 {
                                            l25 = ops::i64_sub(l25, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l13 = ops::i64_add(l13, 1i64);
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_11: {
                if ops::i64_gt_u(l25, 0i64) != 0 {
                    l27 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    vm.deduct_1(host)?;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 57i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l33, 24u32, 3328782663499858976i64)?;
                    ops::i64_store(vm, 0, l33, 32u32, 2320257821945578542i64)?;
                    ops::i64_store(vm, 0, l33, 40u32, 7018130082676898164i64)?;
                    ops::i64_store(vm, 0, l33, 48u32, 7598538394099148132i64)?;
                    ops::i32_store8(vm, 0, l33, 56u32, 100i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 8389754637776527461i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l34, 25u32, 102i32)?;
                    ops::i32_store8(vm, 0, l34, 26u32, 105i32)?;
                    ops::i32_store8(vm, 0, l34, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l34, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l34, 29u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l33, l34, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l27)?;
                    ops::i32_store(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    return Ok(l37);
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l13 = ops::i64_add(l13, 1i64);
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l38 = s_i32_0;
    l39 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, l2)) != 0 {
                break 'blk_13;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l40, host)?;
            l41 = s_i32_0;
            'blk_15: {
                if ops::i32_eq(l41, 271i32) != 0 {
                    l13 = ops::i64_add(l13, 1i64);
                    l39 = 1i32;
                    break 'blk_13;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l41, 2239i32) != 0 {
                    l42 = ops::i64_add(l13, 1i64);
                    'blk_17: {
                        if ops::i64_ge_u(l42, l2) != 0 {
                            l43 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            l45 = l44;
                            l46 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l49, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l49, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l49, 32u32, 2334382385932429600i64)?;
                            ops::i64_store(vm, 0, l49, 40u32, 7379557481919572315i64)?;
                            ops::i32_store8(vm, 0, l49, 48u32, 105i32)?;
                            ops::i32_store8(vm, 0, l49, 49u32, 101i32)?;
                            ops::i32_store8(vm, 0, l49, 50u32, 114i32)?;
                            ops::i32_store8(vm, 0, l49, 51u32, 93i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l49, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, l43)?;
                            ops::i32_store(vm, 0, l51, 4u32, l48)?;
                            ops::i32_store(vm, 0, l51, 8u32, l50)?;
                            l52 = l51;
                            return Ok(l52);
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l42, s_i32_2, host)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l53, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l54 = ops::i64_add(l13, 2i64);
                            'blk_19: {
                                if ops::i64_ge_u(l54, l2) != 0 {
                                    l55 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                    l57 = l56;
                                    l58 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store(vm, 0, l59, 0u32, l57)?;
                                    ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                    l60 = l59;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 45i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                                    ops::i32_store(vm, 0, l61, 4u32, 29i32)?;
                                    ops::i32_store(vm, 0, l61, 8u32, 29i32)?;
                                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l61, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l61, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l61, 32u32, 7152877783871678049i64)?;
                                    ops::i32_store8(vm, 0, l61, 40u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l61, 41u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l61, 42u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l61, 43u32, 51i32)?;
                                    ops::i32_store8(vm, 0, l61, 44u32, 57i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                    l62 = s_i32_1;
                                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                    ops::i32_store(vm, 0, l62, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l62, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l62, 16u32, 2334382385932429600i64)?;
                                    ops::i64_store(vm, 0, l62, 24u32, 7379557481919572315i64)?;
                                    ops::i32_store8(vm, 0, l62, 32u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l62, 33u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l62, 34u32, 114i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l62, 35u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l61, l62, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l63 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store(vm, 0, l64, 0u32, l55)?;
                                    ops::i32_store(vm, 0, l64, 4u32, l60)?;
                                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                                    l65 = l64;
                                    return Ok(l65);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l54, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l38, s_i32_1, host)?;
                            l13 = ops::i64_add(l54, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l38, l53, host)?;
                            l13 = ops::i64_add(l42, 1i64);
                        }
                    }
                } else {
                    'blk_20: {
                        if ops::i32_eq(l41, 255i32) != 0 {
                            l66 = ops::i64_add(l13, 1i64);
                            'blk_21: {
                                if ops::i64_ge_u(l66, l2) != 0 {
                                    l67 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                                    l69 = l68;
                                    l70 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store(vm, 0, l71, 0u32, l69)?;
                                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                                    l72 = l71;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 51i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 35i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 35i32)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l73, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l73, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l73, 32u32, 6566359738646490729i64)?;
                                    ops::i64_store(vm, 0, l73, 40u32, 7594873770396181609i64)?;
                                    ops::i32_store8(vm, 0, l73, 48u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l73, 49u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l73, 50u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l73, host)?;
                                    l74 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l75 = s_i32_0;
                                    ops::i32_store(vm, 0, l75, 0u32, l67)?;
                                    ops::i32_store(vm, 0, l75, 4u32, l72)?;
                                    ops::i32_store(vm, 0, l75, 8u32, l74)?;
                                    l76 = l75;
                                    return Ok(l76);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l66, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l38, s_i32_1, host)?;
                            l13 = ops::i64_add(l66, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l38, l40, host)?;
                            l13 = ops::i64_add(l13, 1i64);
                        }
                    }
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l38, host)?;
    l77 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l39) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l78 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            l80 = l79;
            l81 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l80)?;
            ops::i64_store(vm, 0, l82, 8u32, l81)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 62i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 8101242494742634596i64)?;
            ops::i64_store(vm, 0, l84, 32u32, 3977277031638399348i64)?;
            ops::i64_store(vm, 0, l84, 40u32, 3977277031639297584i64)?;
            ops::i64_store(vm, 0, l84, 48u32, 8389754637776527409i64)?;
            ops::i32_store8(vm, 0, l84, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l84, 57u32, 102i32)?;
            ops::i32_store8(vm, 0, l84, 58u32, 105i32)?;
            ops::i32_store8(vm, 0, l84, 59u32, 101i32)?;
            ops::i32_store8(vm, 0, l84, 60u32, 114i32)?;
            ops::i32_store8(vm, 0, l84, 61u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l84, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l78)?;
            ops::i32_store(vm, 0, l86, 4u32, l83)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            return Ok(l87);
        } else {
        }
    }
    l88 = 0i32;
    l89 = l77;
    vm.deduct_1(host)?;
    l90 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    l94 = l93;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l95 = s_i32_0;
    ops::i32_store(vm, 0, l95, 0u32, l88)?;
    ops::i32_store(vm, 0, l95, 4u32, l92)?;
    ops::i32_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_2a9dc758cb9d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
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
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = l4;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 8319108854100224288i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 2338340626399456873i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l11, 48u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l6)?;
            ops::i32_store8(vm, 0, l13, 4u32, l7)?;
            ops::i32_store(vm, 0, l13, 8u32, l9)?;
            ops::i64_store(vm, 0, l13, 16u32, l10)?;
            ops::i32_store(vm, 0, l13, 24u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, s_i32_3, host)?;
    l15 = 1114370i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = l4;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l19)?;
            ops::i32_store8(vm, 0, l25, 4u32, l20)?;
            ops::i32_store(vm, 0, l25, 8u32, l22)?;
            ops::i64_store(vm, 0, l25, 16u32, l23)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l27 = l4;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            l31 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 3611996045403299955i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 3611996045634844725i64)?;
            ops::i64_store(vm, 0, l32, 48u32, 7881706585693632821i64)?;
            ops::i32_store8(vm, 0, l32, 56u32, 101i32)?;
            ops::i32_store8(vm, 0, l32, 57u32, 116i32)?;
            ops::i32_store8(vm, 0, l32, 58u32, 101i32)?;
            ops::i32_store8(vm, 0, l32, 59u32, 114i32)?;
            ops::i32_store8(vm, 0, l32, 60u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l33 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 7308895112555032419i64)?;
            ops::i32_store8(vm, 0, l33, 24u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l27)?;
            ops::i32_store8(vm, 0, l35, 4u32, l28)?;
            ops::i32_store(vm, 0, l35, 8u32, l30)?;
            ops::i64_store(vm, 0, l35, 16u32, l31)?;
            ops::i32_store(vm, 0, l35, 24u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l5, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l4, l1, l5, l3, 1i32, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l38 = l37;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, 0i64, host)?;
    l39 = s_i32_0;
    l40 = l39;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            l41 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l37, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l42 = l4;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    l46 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
                    l47 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l47, 16u32, 8746398594471190892i64)?;
                    ops::i64_store(vm, 0, l47, 24u32, 7310021098310300192i64)?;
                    ops::i64_store(vm, 0, l47, 32u32, 7453010376530141299i64)?;
                    ops::i64_store(vm, 0, l47, 40u32, 7598263560126358892i64)?;
                    ops::i32_store8(vm, 0, l47, 48u32, 110i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
                    l48 = s_i32_1;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l48, 16u32, 7887324063362735463i64)?;
                    ops::i32_store8(vm, 0, l48, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l48, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l48, 26u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l47, l48, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l50, 4u32, l43)?;
                    ops::i32_store(vm, 0, l50, 8u32, l45)?;
                    ops::i64_store(vm, 0, l50, 16u32, l46)?;
                    ops::i32_store(vm, 0, l50, 24u32, l49)?;
                    l51 = l50;
                    return Ok(l51);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l52 = s_i32_0;
            l53 = l4;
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
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l59, 8u32, l56)?;
            ops::i64_store(vm, 0, l59, 16u32, l57)?;
            ops::i32_store(vm, 0, l59, 24u32, l58)?;
            l60 = l59;
            return Ok(l60);
        }
    }
    l61 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l37, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l62 = l4;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            l66 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l67, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l67, 24u32, 3330470413848495136i64)?;
            ops::i64_store(vm, 0, l67, 32u32, 2321945572294214702i64)?;
            ops::i64_store(vm, 0, l67, 40u32, 7310579615589884272i64)?;
            ops::i64_store(vm, 0, l67, 48u32, 7953757303460143218i64)?;
            ops::i32_store8(vm, 0, l67, 56u32, 103i32)?;
            ops::i32_store8(vm, 0, l67, 57u32, 46i32)?;
            ops::i32_store8(vm, 0, l67, 58u32, 115i32)?;
            ops::i32_store8(vm, 0, l67, 59u32, 97i32)?;
            ops::i32_store8(vm, 0, l67, 60u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l67, host)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l62)?;
            ops::i32_store8(vm, 0, l69, 4u32, l63)?;
            ops::i32_store(vm, 0, l69, 8u32, l65)?;
            ops::i64_store(vm, 0, l69, 16u32, l66)?;
            ops::i32_store(vm, 0, l69, 24u32, l68)?;
            l70 = l69;
            return Ok(l70);
        } else {
        }
    }
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, s_i32_3, host)?;
    l71 = 1114371i64;
    l72 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_2;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l73, host)?;
    l74 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l75 = l4;
            l76 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            l79 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, l75)?;
            ops::i32_store8(vm, 0, l81, 4u32, l76)?;
            ops::i32_store(vm, 0, l81, 8u32, l78)?;
            ops::i64_store(vm, 0, l81, 16u32, l79)?;
            ops::i32_store(vm, 0, l81, 24u32, l80)?;
            l82 = l81;
            return Ok(l82);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 5u32)?;
    'blk_9: {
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
            l87 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l88, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l88, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l88, 32u32, 7814980523677524083i64)?;
            ops::i64_store(vm, 0, l88, 40u32, 8312273157258944633i64)?;
            ops::i64_store(vm, 0, l88, 48u32, 6998696519749169780i64)?;
            ops::i32_store8(vm, 0, l88, 56u32, 114i32)?;
            ops::i32_store8(vm, 0, l88, 57u32, 103i32)?;
            ops::i32_store8(vm, 0, l88, 58u32, 117i32)?;
            ops::i32_store8(vm, 0, l88, 59u32, 109i32)?;
            ops::i32_store8(vm, 0, l88, 60u32, 101i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l89 = s_i32_1;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l89, 16u32, 8245922028362691694i64)?;
            ops::i64_store(vm, 0, l89, 24u32, 4122256148613308517i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l88, l89, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l83)?;
            ops::i32_store8(vm, 0, l91, 4u32, l84)?;
            ops::i32_store(vm, 0, l91, 8u32, l86)?;
            ops::i64_store(vm, 0, l91, 16u32, l87)?;
            ops::i32_store(vm, 0, l91, 24u32, l90)?;
            l92 = l91;
            return Ok(l92);
        } else {
        }
    }
    l93 = ops::i64_add(l5, 1i64);
    l94 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l61, ops::i64_sub(ops::i64_extend_i32_u(s_i32_1), 1i64), s_i32_2, host)?;
            l95 = s_i32_0;
            l96 = 10i64;
            l97 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_2;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, l95, l98, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l100 = l4;
                    l101 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    l103 = l102;
                    l104 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, l100)?;
                    ops::i32_store8(vm, 0, l106, 4u32, l101)?;
                    ops::i32_store(vm, 0, l106, 8u32, l103)?;
                    ops::i64_store(vm, 0, l106, 16u32, l104)?;
                    ops::i32_store(vm, 0, l106, 24u32, l105)?;
                    l107 = l106;
                    return Ok(l107);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 5u32)?;
            l94 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l108 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l108, l61, host)?;
    'blk_12: {
        if ops::i32_eqz(l94) != 0 {
            l109 = 10i64;
            l110 = 0i64;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_1;
            ops::i64_store(vm, 0, l111, 0u32, l109)?;
            ops::i64_store(vm, 0, l111, 8u32, l110)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l108, l111, host)?;
        } else {
        }
    }
    l112 = l4;
    l113 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l108, host)?;
    vm.deduct_1(host)?;
    l114 = s_i32_0;
    l115 = l93;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    l117 = l116;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, l112)?;
    ops::i32_store8(vm, 0, l118, 4u32, l113)?;
    ops::i32_store(vm, 0, l118, 8u32, l114)?;
    ops::i64_store(vm, 0, l118, 16u32, l115)?;
    ops::i32_store(vm, 0, l118, 24u32, l117)?;
    l119 = l118;
    return Ok(l119);
    }

    #[inline(never)]
    pub fn f_2372f2198261_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l57: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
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
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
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
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8675375877332951414i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 7957695011165139568i64)?;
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
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, s_i32_2, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l6, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l18 = s_i32_0;
            l19 = l1;
            l20 = l6;
            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
            l21 = s_i64_0;
            'blk_3: {
                if ops::i64_le_u(l20, l21) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l21, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l22 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l19, l20, l21, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                } else {
                    l25 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                    l30 = s_i32_0;
                    l31 = l5;
                    l32 = 1i32;
                    l33 = l30;
                    s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                    l34 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l37, 4u32, l32)?;
                    ops::i32_store(vm, 0, l37, 8u32, l33)?;
                    ops::i64_store(vm, 0, l37, 16u32, l34)?;
                    ops::i32_store(vm, 0, l37, 24u32, l36)?;
                    l38 = l37;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
                } else {
                    l39 = l5;
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l44, 24u32, 8511913682519814758i64)?;
                    ops::i64_store(vm, 0, l44, 32u32, 7596573254445526113i64)?;
                    ops::i32_store8(vm, 0, l44, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l44, 41u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l44, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l46, 4u32, l40)?;
                    ops::i32_store(vm, 0, l46, 8u32, l42)?;
                    ops::i64_store(vm, 0, l46, 16u32, l43)?;
                    ops::i32_store(vm, 0, l46, 24u32, l45)?;
                    l47 = l46;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l47));
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                    l48 = s_i32_0;
                    l49 = l5;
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
                    l56 = l55;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l56));
                } else {
                }
            }
        }
    }
    l57 = 1114652i64;
    l58 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l59 = s_i32_2;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l59, host)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l61 = l5;
            l62 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            l64 = l63;
            l65 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l61)?;
            ops::i32_store8(vm, 0, l67, 4u32, l62)?;
            ops::i32_store(vm, 0, l67, 8u32, l64)?;
            ops::i64_store(vm, 0, l67, 16u32, l65)?;
            ops::i32_store(vm, 0, l67, 24u32, l66)?;
            l68 = l67;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l68));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 5u32)?;
    l69 = s_i32_0;
    l70 = 0i32;
    'blk_8: {
        if ops::i32_eqz(l69) != 0 {
            l71 = 1114388i64;
            l72 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_2;
            ops::i64_store(vm, 0, l73, 0u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l73, host)?;
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l75 = l5;
                    l76 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    l79 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, l75)?;
                    ops::i32_store8(vm, 0, l81, 4u32, l76)?;
                    ops::i32_store(vm, 0, l81, 8u32, l78)?;
                    ops::i64_store(vm, 0, l81, 16u32, l79)?;
                    ops::i32_store(vm, 0, l81, 24u32, l80)?;
                    l82 = l81;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 5u32)?;
            l69 = s_i32_0;
            l70 = 1i32;
        } else {
        }
    }
    'blk_10: {
        if l69 != 0 {
            let __t0 = l5;
            let __t1 = l1;
            let __t2 = l2;
            let __t3 = l6;
            let __t4 = l70;
            let __t5 = l3;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3, __t4, __t5);
        } else {
        }
    }
    l83 = 1114509i64;
    l84 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l85 = s_i32_2;
    ops::i64_store(vm, 0, l85, 0u32, l83)?;
    ops::i64_store(vm, 0, l85, 8u32, l84)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l85, host)?;
    l86 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
    'blk_11: {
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
            s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, l87)?;
            ops::i32_store8(vm, 0, l93, 4u32, l88)?;
            ops::i32_store(vm, 0, l93, 8u32, l90)?;
            ops::i64_store(vm, 0, l93, 16u32, l91)?;
            ops::i32_store(vm, 0, l93, 24u32, l92)?;
            l94 = l93;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l94));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 5u32)?;
    l95 = s_i32_0;
    'blk_12: {
        if ops::i32_eqz(l95) != 0 {
            l96 = 1114673i64;
            l97 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_2;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l98, host)?;
            l99 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l100 = l5;
                    l101 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    l103 = l102;
                    l104 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, l100)?;
                    ops::i32_store8(vm, 0, l106, 4u32, l101)?;
                    ops::i32_store(vm, 0, l106, 8u32, l103)?;
                    ops::i64_store(vm, 0, l106, 16u32, l104)?;
                    ops::i32_store(vm, 0, l106, 24u32, l105)?;
                    l107 = l106;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l107));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 5u32)?;
            l95 = s_i32_0;
        } else {
        }
    }
    'blk_14: {
        if l95 != 0 {
            let __t6 = l5;
            let __t7 = l1;
            let __t8 = l2;
            let __t9 = l6;
            let __t10 = l3;
            let __t11 = l4;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 9usize, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    l108 = 1114368i64;
    l109 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l110 = s_i32_2;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l16, l110, host)?;
    l111 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l111, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l111, 4u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l112 = l5;
            l113 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            l116 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l111, 8u32)?;
            l117 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, l112)?;
            ops::i32_store8(vm, 0, l118, 4u32, l113)?;
            ops::i32_store(vm, 0, l118, 8u32, l115)?;
            ops::i64_store(vm, 0, l118, 16u32, l116)?;
            ops::i32_store(vm, 0, l118, 24u32, l117)?;
            l119 = l118;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l119));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l111, 5u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 10usize, l5, l1, l6, l3, host)?;
            l120 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l120, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l121 = l120;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l121));
                } else {
                }
            }
            l122 = l5;
            l123 = 1i32;
            l124 = 1114376i64;
            l125 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i64_store(vm, 0, l126, 0u32, l124)?;
            ops::i64_store(vm, 0, l126, 8u32, l125)?;
            s_i32_1 = ops::i32_load(vm, 0, l120, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l126, s_i32_1, host)?;
            l127 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l120, 16u32)?;
            l128 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            l130 = l129;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l131 = s_i32_0;
            ops::i32_store(vm, 0, l131, 0u32, l122)?;
            ops::i32_store8(vm, 0, l131, 4u32, l123)?;
            ops::i32_store(vm, 0, l131, 8u32, l127)?;
            ops::i64_store(vm, 0, l131, 16u32, l128)?;
            ops::i32_store(vm, 0, l131, 24u32, l130)?;
            l132 = l131;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l132));
        } else {
        }
    }
    l133 = l5;
    l134 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    l136 = l135;
    l137 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l138, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l138, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l138, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l138, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l138, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l138, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l138, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l138, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l138, host)?;
    l139 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l140 = s_i32_0;
    ops::i32_store(vm, 0, l140, 0u32, l133)?;
    ops::i32_store8(vm, 0, l140, 4u32, l134)?;
    ops::i32_store(vm, 0, l140, 8u32, l136)?;
    ops::i64_store(vm, 0, l140, 16u32, l137)?;
    ops::i32_store(vm, 0, l140, 24u32, l139)?;
    l141 = l140;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l141));
    }

    #[inline(never)]
    pub fn f_2372f2198261(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2372f2198261_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c65cceba152b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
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
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l7 = l0;
    l8 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), l2), host)?;
    l9 = s_i32_0;
    l10 = l2;
    l11 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l12 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l12)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, l10, host)?;
            l10 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l10, l12) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l10, s_i32_2, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 62i32, host)?;
                    l14 = s_i32_3;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 46i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 46i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l14, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l14, 24u32, 8243124909658808421i64)?;
                    ops::i64_store(vm, 0, l14, 32u32, 8391736016636110196i64)?;
                    ops::i64_store(vm, 0, l14, 40u32, 7142834830620061289i64)?;
                    ops::i64_store(vm, 0, l14, 48u32, 8462094514329837928i64)?;
                    ops::i32_store8(vm, 0, l14, 56u32, 110i32)?;
                    ops::i32_store8(vm, 0, l14, 57u32, 100i32)?;
                    ops::i32_store8(vm, 0, l14, 58u32, 32i32)?;
                    ops::i32_store8(vm, 0, l14, 59u32, 105i32)?;
                    ops::i32_store8(vm, 0, l14, 60u32, 110i32)?;
                    ops::i32_store8(vm, 0, l14, 61u32, 32i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 37i32, host)?;
                    l15 = s_i32_4;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l15, 16u32, 7431059667674167635i64)?;
                    ops::i64_store(vm, 0, l15, 24u32, 7020675452145525106i64)?;
                    ops::i32_store8(vm, 0, l15, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l15, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l15, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l15, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l15, 36u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l15, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
                    let __t0 = l7;
                    let __t1 = l8;
                    let __t2 = l10;
                    let __t3 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            'blk_5: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l4, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_3 = ops::i32_load(vm, 0, l16, 8u32)?;
                            let __t4 = l7;
                            let __t5 = l8;
                            let __t6 = l10;
                            let __t7 = s_i32_3;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 5u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l11 = 1i32;
                            l10 = ops::i64_add(l10, 1i64);
                            break 'blk_1;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l13, host)?;
            l17 = s_i32_0;
            'blk_8: {
                if ops::i32_eq(l17, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l17, 2239i32);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l7, l1, l17, l10, l12, l8, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l19 = l18;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l18, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l18, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l9, l13, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l7, l13, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l20, 8u32)?;
                    let __t8 = l7;
                    let __t9 = l8;
                    let __t10 = l10;
                    let __t11 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t8, __t9, __t10, __t11);
                } else {
                }
            }
            l21 = 1114347i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l24, 8u32)?;
                    let __t12 = l7;
                    let __t13 = l8;
                    let __t14 = l10;
                    let __t15 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t12, __t13, __t14, __t15);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 5u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l25 = 1114348i64;
                    vm.deduct_1(host)?;
                    l26 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l27 = s_i32_4;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_c65cceba152b(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l27, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l28 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l29 = l28;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l28, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l28, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l30 = 1114653i64;
            l31 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l32 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l33, 8u32)?;
                    let __t16 = l7;
                    let __t17 = l8;
                    let __t18 = l10;
                    let __t19 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 5u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l34 = 1114654i64;
                    l35 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l36 = s_i32_4;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_c65cceba152b(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l36, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l38 = l37;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l37, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_19: {
                if ops::i32_eq(l17, 270i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 18usize, l7, l1, l10, l12, l5, l8, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l40 = l39;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l39, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l41 = 1114380i64;
            l42 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l43 = s_i32_2;
            ops::i64_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l44, 8u32)?;
                    let __t20 = l7;
                    let __t21 = l8;
                    let __t22 = l10;
                    let __t23 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t20, __t21, __t22, __t23);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 19usize, l7, l1, l10, l12, l5, l8, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l46 = l45;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l45, 12u32)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l45, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l47 = 1114368i64;
            l48 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l49 = s_i32_2;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l49, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l50, 8u32)?;
                    let __t24 = l7;
                    let __t25 = l8;
                    let __t26 = l10;
                    let __t27 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t24, __t25, __t26, __t27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 5u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 20usize, l7, l1, l13, l10, l8, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l52 = l51;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l52));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l51, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l51, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l7, l13, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l53, 8u32)?;
                    let __t28 = l7;
                    let __t29 = l8;
                    let __t30 = l10;
                    let __t31 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t28, __t29, __t30, __t31);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 5u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 22usize, l7, l1, l10, l8, 0i32, host)?;
                    l54 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_3 = ops::i32_load(vm, 0, l54, 24u32)?;
                            let __t32 = l7;
                            let __t33 = l8;
                            let __t34 = l10;
                            let __t35 = s_i32_3;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t32, __t33, __t34, __t35);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, s_i32_0, 0i64, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                    'blk_30: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                            l56 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l54, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_31: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l56, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l54, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                            l57 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l54, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l54, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l17, 260i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    vm.deduct_1(host)?;
                    'blk_33: {
                        if ops::i32_eq(l17, 6i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l17, 203i32);
                        }
                    }
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l1, l10, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                    'blk_35: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                            l59 = s_i32_0;
                            l60 = l1;
                            l61 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l59, 8u32)?;
                            l62 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l61, l62) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l60, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l62, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l63 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 25usize, l60, l61, l62, host)?;
                                    l64 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i32_store8(vm, 0, l65, 0u32, l63)?;
                                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                                    s_i32_0 = l65;
                                } else {
                                    l66 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                    l68 = l67;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store8(vm, 0, l69, 0u32, l66)?;
                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                    s_i32_0 = l69;
                                }
                            }
                            l70 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                                    l71 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l71, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l59, 8u32)?;
                            l10 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                            'blk_39: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                                    l72 = s_i32_0;
                                    let __t36 = l7;
                                    let __t37 = l8;
                                    let __t38 = l10;
                                    let __t39 = l72;
                                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t36, __t37, __t38, __t39);
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l9, l13, host)?;
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_40: {
        if l3 != 0 {
            s_i32_0 = ops::i32_eqz(l11);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 66i32, host)?;
            l73 = s_i32_3;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l73, 24u32, 2320817473364116512i64)?;
            ops::i64_store(vm, 0, l73, 32u32, 3761948674454745711i64)?;
            ops::i64_store(vm, 0, l73, 40u32, 2334395605573640241i64)?;
            ops::i64_store(vm, 0, l73, 48u32, 7308895112555032419i64)?;
            ops::i64_store(vm, 0, l73, 56u32, 2333783937990074482i64)?;
            ops::i32_store8(vm, 0, l73, 64u32, 100i32)?;
            ops::i32_store8(vm, 0, l73, 65u32, 111i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 22i32, host)?;
            l74 = s_i32_4;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l74, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l74, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l74, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l74, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l74, 20u32, 110i32)?;
            ops::i32_store8(vm, 0, l74, 21u32, 116i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
            let __t40 = l7;
            let __t41 = l8;
            let __t42 = l10;
            let __t43 = s_i32_3;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t40, __t41, __t42, __t43);
        } else {
        }
    }
    l75 = l7;
    l76 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l9, host)?;
    l77 = s_i32_0;
    l78 = l8;
    l79 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l75)?;
    ops::i32_store8(vm, 0, l82, 4u32, l76)?;
    ops::i32_store(vm, 0, l82, 8u32, l77)?;
    ops::i32_store(vm, 0, l82, 12u32, l78)?;
    ops::i64_store(vm, 0, l82, 16u32, l79)?;
    ops::i32_store(vm, 0, l82, 24u32, l81)?;
    l83 = l82;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l83));
    }

    #[inline(never)]
    pub fn f_c65cceba152b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c65cceba152b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
