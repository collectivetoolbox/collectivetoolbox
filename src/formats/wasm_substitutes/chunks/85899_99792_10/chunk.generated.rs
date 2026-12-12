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
    pub fn f_0714c6d49273(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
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
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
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
    let mut l120: i64 = 0i64;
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
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, 0i32, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l6 = s_i32_0;
    l7 = l3;
    l8 = l0;
    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            l18 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l20 = s_i32_0;
            l21 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l21, l20) != 0 {
                        break 'blk_3;
                    }
                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 8i32)), 0u32)?;
                    l22 = s_i64_0;
                    'blk_5: {
                        l23 = l2;
                        l24 = l22;
                        s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                        'blk_6: {
                            if ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l25 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l23, l24, host)?;
                                l26 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l27 = s_i32_0;
                                ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                                ops::i32_store(vm, 0, l27, 4u32, l26)?;
                                s_i32_0 = l27;
                            } else {
                                l28 = 0i32;
                                l29 = 0i32;
                                l30 = 0i32;
                                l31 = 0i32;
                                l32 = 0i32;
                                l33 = 0i32;
                                l34 = 0i32;
                                l35 = 0i64;
                                l36 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l37 = s_i32_0;
                                ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                ops::i64_store(vm, 0, l37, 8u32, l36)?;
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
                                ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                                ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                                l44 = l43;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l45 = s_i32_0;
                                ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                l46 = l45;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                                ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                                l48 = l47;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l49 = s_i32_0;
                                ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                                ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                                l50 = l49;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l51 = s_i32_0;
                                ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                l52 = l51;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l53 = s_i32_0;
                                ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                l54 = l53;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                l55 = s_i32_0;
                                ops::i32_store8(vm, 0, l55, 0u32, l29)?;
                                ops::i32_store8(vm, 0, l55, 1u32, l30)?;
                                ops::i32_store8(vm, 0, l55, 2u32, l31)?;
                                ops::i32_store8(vm, 0, l55, 3u32, l32)?;
                                ops::i32_store8(vm, 0, l55, 4u32, l33)?;
                                ops::i32_store8(vm, 0, l55, 5u32, l34)?;
                                ops::i32_store(vm, 0, l55, 8u32, l38)?;
                                ops::i32_store(vm, 0, l55, 12u32, l40)?;
                                ops::i32_store(vm, 0, l55, 16u32, l42)?;
                                ops::i32_store(vm, 0, l55, 20u32, l44)?;
                                ops::i32_store(vm, 0, l55, 24u32, l46)?;
                                ops::i32_store(vm, 0, l55, 28u32, l48)?;
                                ops::i32_store(vm, 0, l55, 32u32, l50)?;
                                ops::i32_store(vm, 0, l55, 36u32, l52)?;
                                ops::i32_store(vm, 0, l55, 40u32, l54)?;
                                l56 = l55;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l57 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store8(vm, 0, l57, 0u32, l28)?;
                                ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                s_i32_0 = l57;
                            }
                        }
                        l58 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                l59 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l59, 5u32)?;
                            } else {
                                s_i32_0 = 1i32;
                            }
                        }
                        l60 = s_i32_0;
                        l61 = l22;
                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l61, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l62 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l5, l61, host)?;
                                l63 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                l64 = s_i32_0;
                                ops::i32_store8(vm, 0, l64, 0u32, l62)?;
                                ops::i32_store8(vm, 0, l64, 1u32, l63)?;
                                s_i32_0 = l64;
                            } else {
                                l65 = 0i32;
                                l66 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                l67 = s_i32_0;
                                ops::i32_store8(vm, 0, l67, 0u32, l65)?;
                                ops::i32_store8(vm, 0, l67, 1u32, l66)?;
                                s_i32_0 = l67;
                            }
                        }
                        l68 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l68, 1u32)?;
                                l69 = s_i32_0;
                                s_i32_0 = l69;
                            } else {
                                s_i32_0 = 1i32;
                            }
                        }
                        l70 = s_i32_0;
                        'blk_10: {
                            if ops::i32_eqz(l60) != 0 {
                                s_i32_0 = ops::i32_eqz(l70);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_11: {
                            if s_i32_0 != 0 {
                                l71 = l22;
                                l72 = 1i32;
                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                'blk_12: {
                                    if ops::i64_lt_u(l71, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l5, l71, l72, host)?;
                                        l73 = 1i32;
                                        l74 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l75 = s_i32_0;
                                        ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                                        ops::i32_store8(vm, 0, l75, 1u32, l74)?;
                                        s_i32_0 = l75;
                                    } else {
                                        l76 = 0i32;
                                        l77 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l78 = s_i32_0;
                                        ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                                        ops::i32_store8(vm, 0, l78, 1u32, l77)?;
                                        s_i32_0 = l78;
                                    }
                                }
                                l79 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l79, 1u32)?;
                                        l80 = s_i32_0;
                                    }
                                }
                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l6, l22, host)?;
                            } else {
                            }
                        }
                    }
                    l21 = ops::i32_add(l21, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
        } else {
        }
    }
    l81 = 0i64;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_14;
            }
            l82 = l81;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l82, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l83 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l6, l82, host)?;
                    l84 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    s_i32_0 = l85;
                } else {
                    l86 = 0i32;
                    l87 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    s_i32_0 = l88;
                }
            }
            l89 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l89, 8u32)?;
                    l90 = s_i64_0;
                    s_i64_0 = l90;
                } else {
                    break 'blk_14;
                }
            }
            l91 = s_i64_0;
            l81 = ops::i64_add(l81, 1i64);
            l92 = l3;
            l93 = l91;
            s_i32_1 = ops::i32_load(vm, 0, l92, 4u32)?;
            'blk_18: {
                if ops::i64_lt_u(l93, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l94 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l92, l93, host)?;
                    l95 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store8(vm, 0, l96, 0u32, l94)?;
                    ops::i32_store(vm, 0, l96, 4u32, l95)?;
                    s_i32_0 = l96;
                } else {
                    l97 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    l99 = l98;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store8(vm, 0, l100, 0u32, l97)?;
                    ops::i32_store(vm, 0, l100, 4u32, l99)?;
                    s_i32_0 = l100;
                }
            }
            l101 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                    l102 = s_i32_0;
                    l103 = l102;
                    s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
                    l104 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                    l105 = s_i32_0;
                    l106 = 0i32;
                    'blk_20: {
                        'blk_21: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l106, l105) != 0 {
                                break 'blk_20;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l104, ops::i32_mul(l106, 8i32)), 0u32)?;
                            l107 = s_i64_0;
                            'blk_22: {
                                l108 = l2;
                                l109 = l107;
                                s_i32_1 = ops::i32_load(vm, 0, l108, 4u32)?;
                                'blk_23: {
                                    if ops::i64_lt_u(l109, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l110 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l108, l109, host)?;
                                        l111 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                        l112 = s_i32_0;
                                        ops::i32_store8(vm, 0, l112, 0u32, l110)?;
                                        ops::i32_store(vm, 0, l112, 4u32, l111)?;
                                        s_i32_0 = l112;
                                    } else {
                                        l113 = 0i32;
                                        l114 = 0i32;
                                        l115 = 0i32;
                                        l116 = 0i32;
                                        l117 = 0i32;
                                        l118 = 0i32;
                                        l119 = 0i32;
                                        l120 = 0i64;
                                        l121 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l122 = s_i32_0;
                                        ops::i64_store(vm, 0, l122, 0u32, l120)?;
                                        ops::i64_store(vm, 0, l122, 8u32, l121)?;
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
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l132 = s_i32_0;
                                        ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                                        ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                                        l133 = l132;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l134 = s_i32_0;
                                        ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                                        ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                                        l135 = l134;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l136 = s_i32_0;
                                        ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                                        ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                                        l137 = l136;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l138 = s_i32_0;
                                        ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                                        ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                                        l139 = l138;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                        l140 = s_i32_0;
                                        ops::i32_store8(vm, 0, l140, 0u32, l114)?;
                                        ops::i32_store8(vm, 0, l140, 1u32, l115)?;
                                        ops::i32_store8(vm, 0, l140, 2u32, l116)?;
                                        ops::i32_store8(vm, 0, l140, 3u32, l117)?;
                                        ops::i32_store8(vm, 0, l140, 4u32, l118)?;
                                        ops::i32_store8(vm, 0, l140, 5u32, l119)?;
                                        ops::i32_store(vm, 0, l140, 8u32, l123)?;
                                        ops::i32_store(vm, 0, l140, 12u32, l125)?;
                                        ops::i32_store(vm, 0, l140, 16u32, l127)?;
                                        ops::i32_store(vm, 0, l140, 20u32, l129)?;
                                        ops::i32_store(vm, 0, l140, 24u32, l131)?;
                                        ops::i32_store(vm, 0, l140, 28u32, l133)?;
                                        ops::i32_store(vm, 0, l140, 32u32, l135)?;
                                        ops::i32_store(vm, 0, l140, 36u32, l137)?;
                                        ops::i32_store(vm, 0, l140, 40u32, l139)?;
                                        l141 = l140;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                        l142 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l142, 0u32, l113)?;
                                        ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                        s_i32_0 = l142;
                                    }
                                }
                                l143 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
                                'blk_24: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l143, 4u32)?;
                                        l144 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l144, 5u32)?;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l145 = s_i32_0;
                                l146 = l107;
                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                'blk_25: {
                                    if ops::i64_lt_u(l146, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l147 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l5, l146, host)?;
                                        l148 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l149 = s_i32_0;
                                        ops::i32_store8(vm, 0, l149, 0u32, l147)?;
                                        ops::i32_store8(vm, 0, l149, 1u32, l148)?;
                                        s_i32_0 = l149;
                                    } else {
                                        l150 = 0i32;
                                        l151 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l152 = s_i32_0;
                                        ops::i32_store8(vm, 0, l152, 0u32, l150)?;
                                        ops::i32_store8(vm, 0, l152, 1u32, l151)?;
                                        s_i32_0 = l152;
                                    }
                                }
                                l153 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l153, 1u32)?;
                                        l154 = s_i32_0;
                                        s_i32_0 = l154;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l155 = s_i32_0;
                                'blk_27: {
                                    if ops::i32_eqz(l145) != 0 {
                                        s_i32_0 = ops::i32_eqz(l155);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_28: {
                                    if s_i32_0 != 0 {
                                        l156 = l107;
                                        l157 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                        'blk_29: {
                                            if ops::i64_lt_u(l156, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l5, l156, l157, host)?;
                                                l158 = 1i32;
                                                l159 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                                l160 = s_i32_0;
                                                ops::i32_store8(vm, 0, l160, 0u32, l158)?;
                                                ops::i32_store8(vm, 0, l160, 1u32, l159)?;
                                                s_i32_0 = l160;
                                            } else {
                                                l161 = 0i32;
                                                l162 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                                l163 = s_i32_0;
                                                ops::i32_store8(vm, 0, l163, 0u32, l161)?;
                                                ops::i32_store8(vm, 0, l163, 1u32, l162)?;
                                                s_i32_0 = l163;
                                            }
                                        }
                                        l164 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l164, 0u32)?;
                                        'blk_30: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l164, 1u32)?;
                                                l165 = s_i32_0;
                                            }
                                        }
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l6, l107, host)?;
                                    } else {
                                    }
                                }
                            }
                            l106 = ops::i32_add(l106, 1i32);
                            continue 'blk_21;
                            break 'blk_21;
                        }
                    }
                } else {
                }
            }
            continue 'blk_15;
            break 'blk_15;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l6, host)?;
    l166 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l166);
    }

    #[inline(never)]
    pub fn f_767728a05e18(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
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
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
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
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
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
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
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
    let mut l214: i64 = 0i64;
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
    let mut l237: i64 = 0i64;
    let mut l238: i64 = 0i64;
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
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i64 = 0i64;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i64 = 0i64;
    let mut l274: i64 = 0i64;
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
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, l4, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, -1i64, l4, host)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l4)) != 0 {
                break 'blk_1;
            }
            l10 = l2;
            l11 = l9;
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l12 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l12)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    s_i32_0 = l14;
                } else {
                    l15 = 0i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 0i32;
                    l19 = 0i32;
                    l20 = 0i32;
                    l21 = 0i32;
                    l22 = 0i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l42, 1u32, l17)?;
                    ops::i32_store8(vm, 0, l42, 2u32, l18)?;
                    ops::i32_store8(vm, 0, l42, 3u32, l19)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l20)?;
                    ops::i32_store8(vm, 0, l42, 5u32, l21)?;
                    ops::i32_store(vm, 0, l42, 8u32, l25)?;
                    ops::i32_store(vm, 0, l42, 12u32, l27)?;
                    ops::i32_store(vm, 0, l42, 16u32, l29)?;
                    ops::i32_store(vm, 0, l42, 20u32, l31)?;
                    ops::i32_store(vm, 0, l42, 24u32, l33)?;
                    ops::i32_store(vm, 0, l42, 28u32, l35)?;
                    ops::i32_store(vm, 0, l42, 32u32, l37)?;
                    ops::i32_store(vm, 0, l42, 36u32, l39)?;
                    ops::i32_store(vm, 0, l42, 40u32, l41)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store8(vm, 0, l44, 0u32, l15)?;
                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            vm.deduct_1(host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                    l46 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l47 = s_i32_0;
            'blk_5: {
                if l47 != 0 {
                    s_i32_0 = dispatch.call_p_i64_i64_i32_i32_ret_i32(vm, c_map, 6usize, l9, l4, l2, l5, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                    l50 = s_i32_0;
                    l51 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l51, l50) != 0 {
                                break 'blk_6;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l49, ops::i32_mul(l51, 8i32)), 0u32)?;
                            l52 = s_i64_0;
                            'blk_8: {
                                l53 = l52;
                                s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                'blk_9: {
                                    if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l54 = 1i32;
                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l7, l53, host)?;
                                        l55 = s_i64_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l56 = s_i32_0;
                                        ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                                        ops::i64_store(vm, 0, l56, 8u32, l55)?;
                                        s_i32_0 = l56;
                                    } else {
                                        l57 = 0i32;
                                        l58 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l59 = s_i32_0;
                                        ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                                        ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                        s_i32_0 = l59;
                                    }
                                }
                                l60 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
                                'blk_10: {
                                    if s_i32_0 != 0 {
                                        s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                                        l61 = s_i64_0;
                                        s_i64_0 = l61;
                                    } else {
                                        s_i64_0 = 0i64;
                                    }
                                }
                                l62 = s_i64_0;
                                l63 = l52;
                                l64 = ops::i64_add(l62, 1i64);
                                s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l63, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l7, l63, l64, host)?;
                                        l65 = 1i32;
                                        l66 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l67 = s_i32_0;
                                        ops::i32_store8(vm, 0, l67, 0u32, l65)?;
                                        ops::i32_store8(vm, 0, l67, 1u32, l66)?;
                                        s_i32_0 = l67;
                                    } else {
                                        l68 = 0i32;
                                        l69 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l70 = s_i32_0;
                                        ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                        ops::i32_store8(vm, 0, l70, 1u32, l69)?;
                                        s_i32_0 = l70;
                                    }
                                }
                                l71 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l71, 1u32)?;
                                        l72 = s_i32_0;
                                    }
                                }
                                'blk_13: {
                                    if ops::i64_eq(l62, 0i64) != 0 {
                                        l73 = l52;
                                        l74 = l9;
                                        s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                        'blk_14: {
                                            if ops::i64_lt_u(l73, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l8, l73, l74, host)?;
                                                l75 = 1i32;
                                                l76 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l77 = s_i32_0;
                                                ops::i32_store8(vm, 0, l77, 0u32, l75)?;
                                                ops::i32_store8(vm, 0, l77, 1u32, l76)?;
                                                s_i32_0 = l77;
                                            } else {
                                                l78 = 0i32;
                                                l79 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l80 = s_i32_0;
                                                ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                                                ops::i32_store8(vm, 0, l80, 1u32, l79)?;
                                                s_i32_0 = l80;
                                            }
                                        }
                                        l81 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
                                        'blk_15: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l81, 1u32)?;
                                                l82 = s_i32_0;
                                            }
                                        }
                                    } else {
                                    }
                                }
                            }
                            l51 = ops::i32_add(l51, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                } else {
                }
            }
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, -1i64, l4, host)?;
    l83 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, 0i32, l4, host)?;
    l84 = s_i32_0;
    l85 = 0i64;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l85, l4)) != 0 {
                break 'blk_16;
            }
            l86 = l2;
            l87 = l85;
            s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
            'blk_18: {
                if ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l88 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l86, l87, host)?;
                    l89 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                    s_i32_0 = l90;
                } else {
                    l91 = 0i32;
                    l92 = 0i32;
                    l93 = 0i32;
                    l94 = 0i32;
                    l95 = 0i32;
                    l96 = 0i32;
                    l97 = 0i32;
                    l98 = 0i64;
                    l99 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                    l101 = l100;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    l103 = l102;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    l105 = l104;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    l107 = l106;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                    l113 = l112;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                    l115 = l114;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                    l117 = l116;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store8(vm, 0, l118, 0u32, l92)?;
                    ops::i32_store8(vm, 0, l118, 1u32, l93)?;
                    ops::i32_store8(vm, 0, l118, 2u32, l94)?;
                    ops::i32_store8(vm, 0, l118, 3u32, l95)?;
                    ops::i32_store8(vm, 0, l118, 4u32, l96)?;
                    ops::i32_store8(vm, 0, l118, 5u32, l97)?;
                    ops::i32_store(vm, 0, l118, 8u32, l101)?;
                    ops::i32_store(vm, 0, l118, 12u32, l103)?;
                    ops::i32_store(vm, 0, l118, 16u32, l105)?;
                    ops::i32_store(vm, 0, l118, 20u32, l107)?;
                    ops::i32_store(vm, 0, l118, 24u32, l109)?;
                    ops::i32_store(vm, 0, l118, 28u32, l111)?;
                    ops::i32_store(vm, 0, l118, 32u32, l113)?;
                    ops::i32_store(vm, 0, l118, 36u32, l115)?;
                    ops::i32_store(vm, 0, l118, 40u32, l117)?;
                    l119 = l118;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store8(vm, 0, l120, 0u32, l91)?;
                    ops::i32_store(vm, 0, l120, 4u32, l119)?;
                    s_i32_0 = l120;
                }
            }
            vm.deduct_1(host)?;
            l121 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                    l122 = s_i32_0;
                    s_i32_0 = l122;
                } else {
                    break 'blk_16;
                }
            }
            l123 = s_i32_0;
            l124 = l6;
            l125 = l85;
            s_i32_1 = ops::i32_load(vm, 0, l124, 4u32)?;
            'blk_20: {
                if ops::i64_lt_u(l125, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l126 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l124, l125, host)?;
                    l127 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store8(vm, 0, l128, 0u32, l126)?;
                    ops::i32_store8(vm, 0, l128, 1u32, l127)?;
                    s_i32_0 = l128;
                } else {
                    l129 = 0i32;
                    l130 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                    ops::i32_store8(vm, 0, l131, 1u32, l130)?;
                    s_i32_0 = l131;
                }
            }
            l132 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 1u32)?;
                    l133 = s_i32_0;
                    s_i32_0 = l133;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l134 = s_i32_0;
            l135 = l85;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            'blk_22: {
                if ops::i64_lt_u(l135, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l136 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l7, l135, host)?;
                    l137 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store8(vm, 0, l138, 0u32, l136)?;
                    ops::i64_store(vm, 0, l138, 8u32, l137)?;
                    s_i32_0 = l138;
                } else {
                    l139 = 0i32;
                    l140 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l141 = s_i32_0;
                    ops::i32_store8(vm, 0, l141, 0u32, l139)?;
                    ops::i64_store(vm, 0, l141, 8u32, l140)?;
                    s_i32_0 = l141;
                }
            }
            l142 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l142, 8u32)?;
                    l143 = s_i64_0;
                    s_i64_0 = l143;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l144 = s_i64_0;
            l145 = l85;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            'blk_24: {
                if ops::i64_lt_u(l145, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l146 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l8, l145, host)?;
                    l147 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l148 = s_i32_0;
                    ops::i32_store8(vm, 0, l148, 0u32, l146)?;
                    ops::i64_store(vm, 0, l148, 8u32, l147)?;
                    s_i32_0 = l148;
                } else {
                    l149 = 0i32;
                    l150 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store8(vm, 0, l151, 0u32, l149)?;
                    ops::i64_store(vm, 0, l151, 8u32, l150)?;
                    s_i32_0 = l151;
                }
            }
            l152 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l152, 8u32)?;
                    l153 = s_i64_0;
                    s_i64_0 = l153;
                } else {
                    s_i64_0 = -1i64;
                }
            }
            l154 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l123, 5u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    'blk_27: {
                        if ops::i32_eqz(l134) != 0 {
                            'blk_28: {
                                if ops::i64_eq(l144, 1i64) != 0 {
                                    s_i32_0 = ops::i64_ne(l154, -1i64);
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
            'blk_29: {
                if s_i32_0 != 0 {
                    l155 = l2;
                    l156 = l154;
                    s_i32_1 = ops::i32_load(vm, 0, l155, 4u32)?;
                    'blk_30: {
                        if ops::i64_lt_u(l156, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l157 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l155, l156, host)?;
                            l158 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l159 = s_i32_0;
                            ops::i32_store8(vm, 0, l159, 0u32, l157)?;
                            ops::i32_store(vm, 0, l159, 4u32, l158)?;
                            s_i32_0 = l159;
                        } else {
                            l160 = 0i32;
                            l161 = 0i32;
                            l162 = 0i32;
                            l163 = 0i32;
                            l164 = 0i32;
                            l165 = 0i32;
                            l166 = 0i32;
                            l167 = 0i64;
                            l168 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l169 = s_i32_0;
                            ops::i64_store(vm, 0, l169, 0u32, l167)?;
                            ops::i64_store(vm, 0, l169, 8u32, l168)?;
                            l170 = l169;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l171 = s_i32_0;
                            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                            l172 = l171;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                            l174 = l173;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l175 = s_i32_0;
                            ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                            ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                            l176 = l175;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l177 = s_i32_0;
                            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                            l178 = l177;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l179 = s_i32_0;
                            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
                            ops::i32_store(vm, 0, l179, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l179, 8u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
                            l180 = l179;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l181 = s_i32_0;
                            ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                            ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                            l182 = l181;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l183 = s_i32_0;
                            ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
                            ops::i32_store(vm, 0, l183, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l183, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
                            l184 = l183;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l185 = s_i32_0;
                            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                            l186 = l185;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l187 = s_i32_0;
                            ops::i32_store8(vm, 0, l187, 0u32, l161)?;
                            ops::i32_store8(vm, 0, l187, 1u32, l162)?;
                            ops::i32_store8(vm, 0, l187, 2u32, l163)?;
                            ops::i32_store8(vm, 0, l187, 3u32, l164)?;
                            ops::i32_store8(vm, 0, l187, 4u32, l165)?;
                            ops::i32_store8(vm, 0, l187, 5u32, l166)?;
                            ops::i32_store(vm, 0, l187, 8u32, l170)?;
                            ops::i32_store(vm, 0, l187, 12u32, l172)?;
                            ops::i32_store(vm, 0, l187, 16u32, l174)?;
                            ops::i32_store(vm, 0, l187, 20u32, l176)?;
                            ops::i32_store(vm, 0, l187, 24u32, l178)?;
                            ops::i32_store(vm, 0, l187, 28u32, l180)?;
                            ops::i32_store(vm, 0, l187, 32u32, l182)?;
                            ops::i32_store(vm, 0, l187, 36u32, l184)?;
                            ops::i32_store(vm, 0, l187, 40u32, l186)?;
                            l188 = l187;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l189 = s_i32_0;
                            ops::i32_store8(vm, 0, l189, 0u32, l160)?;
                            ops::i32_store(vm, 0, l189, 4u32, l188)?;
                            s_i32_0 = l189;
                        }
                    }
                    l190 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l190, 4u32)?;
                            l191 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l191, 0u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l123, 0u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l192 = s_i32_0;
                    'blk_32: {
                        if l192 != 0 {
                            l193 = l85;
                            l194 = l154;
                            s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
                            'blk_33: {
                                if ops::i64_lt_u(l193, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l83, l193, l194, host)?;
                                    l195 = 1i32;
                                    l196 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l197 = s_i32_0;
                                    ops::i32_store8(vm, 0, l197, 0u32, l195)?;
                                    ops::i32_store8(vm, 0, l197, 1u32, l196)?;
                                    s_i32_0 = l197;
                                } else {
                                    l198 = 0i32;
                                    l199 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l200 = s_i32_0;
                                    ops::i32_store8(vm, 0, l200, 0u32, l198)?;
                                    ops::i32_store8(vm, 0, l200, 1u32, l199)?;
                                    s_i32_0 = l200;
                                }
                            }
                            l201 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l201, 0u32)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l201, 1u32)?;
                                    l202 = s_i32_0;
                                }
                            }
                            l203 = l85;
                            l204 = 1i32;
                            s_i32_1 = ops::i32_load(vm, 0, l84, 4u32)?;
                            'blk_35: {
                                if ops::i64_lt_u(l203, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l84, l203, l204, host)?;
                                    l205 = 1i32;
                                    l206 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l207 = s_i32_0;
                                    ops::i32_store8(vm, 0, l207, 0u32, l205)?;
                                    ops::i32_store8(vm, 0, l207, 1u32, l206)?;
                                    s_i32_0 = l207;
                                } else {
                                    l208 = 0i32;
                                    l209 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l210 = s_i32_0;
                                    ops::i32_store8(vm, 0, l210, 0u32, l208)?;
                                    ops::i32_store8(vm, 0, l210, 1u32, l209)?;
                                    s_i32_0 = l210;
                                }
                            }
                            l211 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l211, 0u32)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l211, 1u32)?;
                                    l212 = s_i32_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l85 = ops::i64_add(l85, 1i64);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l4, host)?;
    l213 = s_i32_0;
    l214 = 0i64;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l214, l4)) != 0 {
                break 'blk_37;
            }
            l215 = l214;
            s_i32_1 = ops::i32_load(vm, 0, l84, 4u32)?;
            'blk_39: {
                if ops::i64_lt_u(l215, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l216 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l84, l215, host)?;
                    l217 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l218 = s_i32_0;
                    ops::i32_store8(vm, 0, l218, 0u32, l216)?;
                    ops::i32_store8(vm, 0, l218, 1u32, l217)?;
                    s_i32_0 = l218;
                } else {
                    l219 = 0i32;
                    l220 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l221 = s_i32_0;
                    ops::i32_store8(vm, 0, l221, 0u32, l219)?;
                    ops::i32_store8(vm, 0, l221, 1u32, l220)?;
                    s_i32_0 = l221;
                }
            }
            l222 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l222, 0u32)?;
            'blk_40: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l222, 1u32)?;
                    l223 = s_i32_0;
                    s_i32_0 = l223;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l224 = s_i32_0;
            'blk_41: {
                if ops::i32_eqz(l224) != 0 {
                    l225 = l2;
                    l226 = l214;
                    s_i32_1 = ops::i32_load(vm, 0, l225, 4u32)?;
                    'blk_42: {
                        if ops::i64_lt_u(l226, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l227 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l225, l226, host)?;
                            l228 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l229 = s_i32_0;
                            ops::i32_store8(vm, 0, l229, 0u32, l227)?;
                            ops::i32_store(vm, 0, l229, 4u32, l228)?;
                            s_i32_0 = l229;
                        } else {
                            l230 = 0i32;
                            l231 = 0i32;
                            l232 = 0i32;
                            l233 = 0i32;
                            l234 = 0i32;
                            l235 = 0i32;
                            l236 = 0i32;
                            l237 = 0i64;
                            l238 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l239 = s_i32_0;
                            ops::i64_store(vm, 0, l239, 0u32, l237)?;
                            ops::i64_store(vm, 0, l239, 8u32, l238)?;
                            l240 = l239;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l241 = s_i32_0;
                            ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                            ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                            l242 = l241;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l243 = s_i32_0;
                            ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                            ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                            l244 = l243;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l245 = s_i32_0;
                            ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
                            ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
                            l246 = l245;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l247 = s_i32_0;
                            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                            ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                            l248 = l247;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l249 = s_i32_0;
                            ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                            ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                            l250 = l249;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l251 = s_i32_0;
                            ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                            ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                            l252 = l251;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l253 = s_i32_0;
                            ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                            ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                            l254 = l253;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l255 = s_i32_0;
                            ops::i32_store(vm, 0, l255, 0u32, ops::i32_add(l255, 16i32))?;
                            ops::i32_store(vm, 0, l255, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l255, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l255, 12u32, 1i32)?;
                            l256 = l255;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l257 = s_i32_0;
                            ops::i32_store8(vm, 0, l257, 0u32, l231)?;
                            ops::i32_store8(vm, 0, l257, 1u32, l232)?;
                            ops::i32_store8(vm, 0, l257, 2u32, l233)?;
                            ops::i32_store8(vm, 0, l257, 3u32, l234)?;
                            ops::i32_store8(vm, 0, l257, 4u32, l235)?;
                            ops::i32_store8(vm, 0, l257, 5u32, l236)?;
                            ops::i32_store(vm, 0, l257, 8u32, l240)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l257, 12u32, l242)?;
                            ops::i32_store(vm, 0, l257, 16u32, l244)?;
                            ops::i32_store(vm, 0, l257, 20u32, l246)?;
                            ops::i32_store(vm, 0, l257, 24u32, l248)?;
                            ops::i32_store(vm, 0, l257, 28u32, l250)?;
                            ops::i32_store(vm, 0, l257, 32u32, l252)?;
                            ops::i32_store(vm, 0, l257, 36u32, l254)?;
                            ops::i32_store(vm, 0, l257, 40u32, l256)?;
                            l258 = l257;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l259 = s_i32_0;
                            ops::i32_store8(vm, 0, l259, 0u32, l230)?;
                            ops::i32_store(vm, 0, l259, 4u32, l258)?;
                            s_i32_0 = l259;
                        }
                    }
                    l260 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l260, 0u32)?;
                    'blk_43: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l260, 4u32)?;
                            l261 = s_i32_0;
                            s_i32_0 = l261;
                        } else {
                            break 'blk_37;
                        }
                    }
                    l262 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
                    l263 = s_i32_0;
                    l264 = 0i64;
                    'blk_44: {
                        'blk_45: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l264, l4)) != 0 {
                                break 'blk_44;
                            }
                            l265 = l264;
                            s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
                            'blk_46: {
                                if ops::i64_lt_u(l265, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l266 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l83, l265, host)?;
                                    l267 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l268 = s_i32_0;
                                    ops::i32_store8(vm, 0, l268, 0u32, l266)?;
                                    ops::i64_store(vm, 0, l268, 8u32, l267)?;
                                    s_i32_0 = l268;
                                } else {
                                    l269 = 0i32;
                                    l270 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l271 = s_i32_0;
                                    ops::i32_store8(vm, 0, l271, 0u32, l269)?;
                                    ops::i64_store(vm, 0, l271, 8u32, l270)?;
                                    s_i32_0 = l271;
                                }
                            }
                            l272 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l272, 0u32)?;
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l272, 8u32)?;
                                    l273 = s_i64_0;
                                    s_i64_0 = l273;
                                } else {
                                    s_i64_0 = -1i64;
                                }
                            }
                            l274 = s_i64_0;
                            'blk_48: {
                                if ops::i64_eq(l274, l214) != 0 {
                                    l275 = l2;
                                    l276 = l264;
                                    s_i32_1 = ops::i32_load(vm, 0, l275, 4u32)?;
                                    'blk_49: {
                                        if ops::i64_lt_u(l276, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l277 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l275, l276, host)?;
                                            l278 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                            l279 = s_i32_0;
                                            ops::i32_store8(vm, 0, l279, 0u32, l277)?;
                                            ops::i32_store(vm, 0, l279, 4u32, l278)?;
                                            s_i32_0 = l279;
                                        } else {
                                            l280 = 0i32;
                                            l281 = 0i32;
                                            l282 = 0i32;
                                            l283 = 0i32;
                                            l284 = 0i32;
                                            l285 = 0i32;
                                            l286 = 0i32;
                                            l287 = 0i64;
                                            l288 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l289 = s_i32_0;
                                            ops::i64_store(vm, 0, l289, 0u32, l287)?;
                                            ops::i64_store(vm, 0, l289, 8u32, l288)?;
                                            l290 = l289;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l291 = s_i32_0;
                                            ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                                            ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                                            l292 = l291;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l293 = s_i32_0;
                                            ops::i32_store(vm, 0, l293, 0u32, ops::i32_add(l293, 16i32))?;
                                            ops::i32_store(vm, 0, l293, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l293, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l293, 12u32, 1i32)?;
                                            l294 = l293;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l295 = s_i32_0;
                                            ops::i32_store(vm, 0, l295, 0u32, ops::i32_add(l295, 16i32))?;
                                            ops::i32_store(vm, 0, l295, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l295, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l295, 12u32, 1i32)?;
                                            l296 = l295;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l297 = s_i32_0;
                                            ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                                            ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                                            l298 = l297;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l299 = s_i32_0;
                                            ops::i32_store(vm, 0, l299, 0u32, ops::i32_add(l299, 16i32))?;
                                            ops::i32_store(vm, 0, l299, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l299, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l299, 12u32, 1i32)?;
                                            l300 = l299;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l301 = s_i32_0;
                                            ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
                                            ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
                                            l302 = l301;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l303 = s_i32_0;
                                            ops::i32_store(vm, 0, l303, 0u32, ops::i32_add(l303, 16i32))?;
                                            ops::i32_store(vm, 0, l303, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l303, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l303, 12u32, 1i32)?;
                                            l304 = l303;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l305 = s_i32_0;
                                            ops::i32_store(vm, 0, l305, 0u32, ops::i32_add(l305, 16i32))?;
                                            ops::i32_store(vm, 0, l305, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l305, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l305, 12u32, 1i32)?;
                                            l306 = l305;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                            l307 = s_i32_0;
                                            ops::i32_store8(vm, 0, l307, 0u32, l281)?;
                                            ops::i32_store8(vm, 0, l307, 1u32, l282)?;
                                            ops::i32_store8(vm, 0, l307, 2u32, l283)?;
                                            ops::i32_store8(vm, 0, l307, 3u32, l284)?;
                                            ops::i32_store8(vm, 0, l307, 4u32, l285)?;
                                            ops::i32_store8(vm, 0, l307, 5u32, l286)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l307, 8u32, l290)?;
                                            ops::i32_store(vm, 0, l307, 12u32, l292)?;
                                            ops::i32_store(vm, 0, l307, 16u32, l294)?;
                                            ops::i32_store(vm, 0, l307, 20u32, l296)?;
                                            ops::i32_store(vm, 0, l307, 24u32, l298)?;
                                            ops::i32_store(vm, 0, l307, 28u32, l300)?;
                                            ops::i32_store(vm, 0, l307, 32u32, l302)?;
                                            ops::i32_store(vm, 0, l307, 36u32, l304)?;
                                            ops::i32_store(vm, 0, l307, 40u32, l306)?;
                                            l308 = l307;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                            l309 = s_i32_0;
                                            ops::i32_store8(vm, 0, l309, 0u32, l280)?;
                                            ops::i32_store(vm, 0, l309, 4u32, l308)?;
                                            s_i32_0 = l309;
                                        }
                                    }
                                    l310 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l310, 0u32)?;
                                    'blk_50: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l310, 4u32)?;
                                            l311 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l263, l311, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l264 = ops::i64_add(l264, 1i64);
                            continue 'blk_45;
                            break 'blk_45;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l263, 4u32)?;
                    'blk_51: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l213, l262, host)?;
                        } else {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l263, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l262, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l213, s_i32_1, host)?;
                        }
                    }
                } else {
                }
            }
            l214 = ops::i64_add(l214, 1i64);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l213, host)?;
    l312 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l312);
    }

    #[inline(never)]
    pub fn f_13ecf901dd51(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l2, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, 0i32, l2, host)?;
            l6 = s_i32_0;
            l7 = l5;
            l8 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l6, l7, l8, host)?;
                    l9 = 1i32;
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store8(vm, 0, l11, 0u32, l9)?;
                    ops::i32_store8(vm, 0, l11, 1u32, l10)?;
                    s_i32_0 = l11;
                } else {
                    l12 = 0i32;
                    l13 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l12)?;
                    ops::i32_store8(vm, 0, l14, 1u32, l13)?;
                    s_i32_0 = l14;
                }
            }
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 1u32)?;
                    l16 = s_i32_0;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
            l17 = s_i32_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l17, l5, host)?;
            l18 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_5;
                    }
                    l19 = l18;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l20 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l17, l19, host)?;
                            l21 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = l22;
                        } else {
                            l23 = 0i32;
                            l24 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = l25;
                        }
                    }
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                            l27 = s_i64_0;
                            s_i64_0 = l27;
                        } else {
                            break 'blk_5;
                        }
                    }
                    l28 = s_i64_0;
                    l18 = ops::i64_add(l18, 1i64);
                    l29 = l3;
                    l30 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                    'blk_9: {
                        if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            l40 = l39;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                            l42 = s_i32_0;
                            l43 = 0i32;
                            'blk_11: {
                                'blk_12: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l43, l42) != 0 {
                                        break 'blk_11;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l41, ops::i32_mul(l43, 8i32)), 0u32)?;
                                    l44 = s_i64_0;
                                    'blk_13: {
                                        l45 = l44;
                                        s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                                        'blk_14: {
                                            if ops::i64_lt_u(l45, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l46 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l6, l45, host)?;
                                                l47 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l48 = s_i32_0;
                                                ops::i32_store8(vm, 0, l48, 0u32, l46)?;
                                                ops::i32_store8(vm, 0, l48, 1u32, l47)?;
                                                s_i32_0 = l48;
                                            } else {
                                                l49 = 0i32;
                                                l50 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l51 = s_i32_0;
                                                ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                                                ops::i32_store8(vm, 0, l51, 1u32, l50)?;
                                                s_i32_0 = l51;
                                            }
                                        }
                                        l52 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                                        'blk_15: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l52, 1u32)?;
                                                l53 = s_i32_0;
                                                s_i32_0 = l53;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l54 = s_i32_0;
                                        'blk_16: {
                                            if ops::i32_eqz(l54) != 0 {
                                                l55 = l44;
                                                l56 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                                                'blk_17: {
                                                    if ops::i64_lt_u(l55, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l6, l55, l56, host)?;
                                                        l57 = 1i32;
                                                        l58 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                        l59 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                                                        ops::i32_store8(vm, 0, l59, 1u32, l58)?;
                                                        s_i32_0 = l59;
                                                    } else {
                                                        l60 = 0i32;
                                                        l61 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                        l62 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                                                        ops::i32_store8(vm, 0, l62, 1u32, l61)?;
                                                        s_i32_0 = l62;
                                                    }
                                                }
                                                l63 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                                'blk_18: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l63, 1u32)?;
                                                        l64 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l17, l44, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l43 = ops::i32_add(l43, 1i32);
                                    continue 'blk_12;
                                    break 'blk_12;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, s_i32_1, host)?;
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l4, host)?;
    l65 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_e3a9a504bbe9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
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
    let mut l175: i64 = 0i64;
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
    let mut l189: i64 = 0i64;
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
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i64 = 0i64;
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
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, 0i32, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l2, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            l7 = l6;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store8(vm, 0, l10, 1u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l13, 1u32, l12)?;
                    s_i32_0 = l13;
                }
            }
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 1u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l16 = s_i32_0;
            'blk_5: {
                if l16 != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l17 = l3;
            l18 = l6;
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l19 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                } else {
                    l22 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
            l30 = s_i32_0;
            l31 = l6;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l31, l2)) != 0 {
                        break 'blk_8;
                    }
                    l32 = l31;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                    'blk_10: {
                        if ops::i64_lt_u(l32, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l33 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l32, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l33)?;
                            ops::i32_store8(vm, 0, l35, 1u32, l34)?;
                            s_i32_0 = l35;
                        } else {
                            l36 = 0i32;
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                            ops::i32_store8(vm, 0, l38, 1u32, l37)?;
                            s_i32_0 = l38;
                        }
                    }
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 1u32)?;
                            l40 = s_i32_0;
                            s_i32_0 = l40;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l41 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l41) != 0 {
                            l42 = l29;
                            l43 = l31;
                            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l44 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l42, l43, host)?;
                                    l45 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                                    ops::i32_store8(vm, 0, l46, 1u32, l45)?;
                                    s_i32_0 = l46;
                                } else {
                                    l47 = 0i32;
                                    l48 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l49 = s_i32_0;
                                    ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                    ops::i32_store8(vm, 0, l49, 1u32, l48)?;
                                    s_i32_0 = l49;
                                }
                            }
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 1u32)?;
                                    l51 = s_i32_0;
                                    s_i32_0 = l51;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l52 = s_i32_0;
                            l53 = l3;
                            l54 = l31;
                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                            'blk_15: {
                                if ops::i64_lt_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l55 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                    s_i32_0 = l57;
                                } else {
                                    l58 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                    l60 = l59;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store8(vm, 0, l61, 0u32, l58)?;
                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                    s_i32_0 = l61;
                                }
                            }
                            l62 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                    l63 = s_i32_0;
                                    s_i32_0 = l63;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                    s_i32_0 = l64;
                                }
                            }
                            l65 = s_i32_0;
                            l66 = l65;
                            l67 = l6;
                            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
                            'blk_17: {
                                if ops::i64_lt_u(l67, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l68 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l66, l67, host)?;
                                    l69 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                    ops::i32_store8(vm, 0, l70, 1u32, l69)?;
                                    s_i32_0 = l70;
                                } else {
                                    l71 = 0i32;
                                    l72 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store8(vm, 0, l73, 0u32, l71)?;
                                    ops::i32_store8(vm, 0, l73, 1u32, l72)?;
                                    s_i32_0 = l73;
                                }
                            }
                            l74 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 1u32)?;
                                    l75 = s_i32_0;
                                    s_i32_0 = l75;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l76 = s_i32_0;
                            'blk_19: {
                                if l52 != 0 {
                                    s_i32_0 = l76;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l77 = l31;
                                    l78 = 1i32;
                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                    'blk_21: {
                                        if ops::i64_lt_u(l77, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l4, l77, l78, host)?;
                                            l79 = 1i32;
                                            l80 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                            l81 = s_i32_0;
                                            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                                            ops::i32_store8(vm, 0, l81, 1u32, l80)?;
                                            s_i32_0 = l81;
                                        } else {
                                            l82 = 0i32;
                                            l83 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                            l84 = s_i32_0;
                                            ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                                            ops::i32_store8(vm, 0, l84, 1u32, l83)?;
                                            s_i32_0 = l84;
                                        }
                                    }
                                    l85 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 1u32)?;
                                            l86 = s_i32_0;
                                        }
                                    }
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l30, l31, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l31 = ops::i64_add(l31, 1i64);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l30, host)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
            'blk_23: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    l88 = l0;
                    l89 = l6;
                    s_i32_1 = ops::i32_load(vm, 0, l88, 4u32)?;
                    'blk_24: {
                        if ops::i64_lt_u(l89, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l90 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l88, l89, host)?;
                            l91 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store8(vm, 0, l92, 0u32, l90)?;
                            ops::i32_store(vm, 0, l92, 4u32, l91)?;
                            s_i32_0 = l92;
                        } else {
                            l93 = 0i32;
                            l94 = 0i32;
                            l95 = 0i32;
                            l96 = 0i32;
                            l97 = 0i32;
                            l98 = 0i32;
                            l99 = 0i32;
                            l100 = 0i64;
                            l101 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i64_store(vm, 0, l102, 0u32, l100)?;
                            ops::i64_store(vm, 0, l102, 8u32, l101)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            l105 = l104;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l113 = l112;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                            l115 = l114;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                            l117 = l116;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l118 = s_i32_0;
                            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                            l119 = l118;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l120 = s_i32_0;
                            ops::i32_store8(vm, 0, l120, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l120, 1u32, l95)?;
                            ops::i32_store8(vm, 0, l120, 2u32, l96)?;
                            ops::i32_store8(vm, 0, l120, 3u32, l97)?;
                            ops::i32_store8(vm, 0, l120, 4u32, l98)?;
                            ops::i32_store8(vm, 0, l120, 5u32, l99)?;
                            ops::i32_store(vm, 0, l120, 8u32, l103)?;
                            ops::i32_store(vm, 0, l120, 12u32, l105)?;
                            ops::i32_store(vm, 0, l120, 16u32, l107)?;
                            ops::i32_store(vm, 0, l120, 20u32, l109)?;
                            ops::i32_store(vm, 0, l120, 24u32, l111)?;
                            ops::i32_store(vm, 0, l120, 28u32, l113)?;
                            ops::i32_store(vm, 0, l120, 32u32, l115)?;
                            ops::i32_store(vm, 0, l120, 36u32, l117)?;
                            ops::i32_store(vm, 0, l120, 40u32, l119)?;
                            l121 = l120;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store8(vm, 0, l122, 0u32, l93)?;
                            ops::i32_store(vm, 0, l122, 4u32, l121)?;
                            s_i32_0 = l122;
                        }
                    }
                    l123 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l123, 0u32)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
                            l124 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, l124, host)?;
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    l125 = l126;
                    l127 = -1i64;
                    l128 = -1i64;
                    l129 = l87;
                    s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l129, 4u32)?;
                    l131 = s_i32_0;
                    l132 = 0i32;
                    'blk_26: {
                        'blk_27: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l132, l131) != 0 {
                                break 'blk_26;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l130, ops::i32_mul(l132, 8i32)), 0u32)?;
                            l133 = s_i64_0;
                            'blk_28: {
                                l134 = l0;
                                l135 = l133;
                                s_i32_1 = ops::i32_load(vm, 0, l134, 4u32)?;
                                'blk_29: {
                                    if ops::i64_lt_u(l135, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l136 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l134, l135, host)?;
                                        l137 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l138 = s_i32_0;
                                        ops::i32_store8(vm, 0, l138, 0u32, l136)?;
                                        ops::i32_store(vm, 0, l138, 4u32, l137)?;
                                        s_i32_0 = l138;
                                    } else {
                                        l139 = 0i32;
                                        l140 = 0i32;
                                        l141 = 0i32;
                                        l142 = 0i32;
                                        l143 = 0i32;
                                        l144 = 0i32;
                                        l145 = 0i32;
                                        l146 = 0i64;
                                        l147 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l148 = s_i32_0;
                                        ops::i64_store(vm, 0, l148, 0u32, l146)?;
                                        ops::i64_store(vm, 0, l148, 8u32, l147)?;
                                        l149 = l148;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l150 = s_i32_0;
                                        ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                                        ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                                        l151 = l150;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l152 = s_i32_0;
                                        ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                                        ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                                        l153 = l152;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l154 = s_i32_0;
                                        ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                                        ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                                        l155 = l154;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l156 = s_i32_0;
                                        ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                        ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                        l157 = l156;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l158 = s_i32_0;
                                        ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                        ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                        l159 = l158;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l160 = s_i32_0;
                                        ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                                        ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                                        l161 = l160;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l162 = s_i32_0;
                                        ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                                        ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                                        l163 = l162;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l164 = s_i32_0;
                                        ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                                        ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                                        l165 = l164;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                        l166 = s_i32_0;
                                        ops::i32_store8(vm, 0, l166, 0u32, l140)?;
                                        ops::i32_store8(vm, 0, l166, 1u32, l141)?;
                                        ops::i32_store8(vm, 0, l166, 2u32, l142)?;
                                        ops::i32_store8(vm, 0, l166, 3u32, l143)?;
                                        ops::i32_store8(vm, 0, l166, 4u32, l144)?;
                                        ops::i32_store8(vm, 0, l166, 5u32, l145)?;
                                        ops::i32_store(vm, 0, l166, 8u32, l149)?;
                                        ops::i32_store(vm, 0, l166, 12u32, l151)?;
                                        ops::i32_store(vm, 0, l166, 16u32, l153)?;
                                        ops::i32_store(vm, 0, l166, 20u32, l155)?;
                                        ops::i32_store(vm, 0, l166, 24u32, l157)?;
                                        ops::i32_store(vm, 0, l166, 28u32, l159)?;
                                        ops::i32_store(vm, 0, l166, 32u32, l161)?;
                                        ops::i32_store(vm, 0, l166, 36u32, l163)?;
                                        ops::i32_store(vm, 0, l166, 40u32, l165)?;
                                        l167 = l166;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l168 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l168, 0u32, l139)?;
                                        ops::i32_store(vm, 0, l168, 4u32, l167)?;
                                        s_i32_0 = l168;
                                    }
                                }
                                l169 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
                                'blk_30: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l169, 4u32)?;
                                        l170 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l170, 4u32)?;
                                        'blk_31: {
                                            if s_i32_0 != 0 {
                                                s_i32_1 = ops::i32_load(vm, 0, l170, 12u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l125, s_i32_1, host)?;
                                                l125 = s_i32_0;
                                                'blk_32: {
                                                    if ops::i64_eq(l127, -1i64) != 0 {
                                                        l127 = l133;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l170, 5u32)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i64_eq(l128, -1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                l128 = l133;
                                            } else {
                                            }
                                        }
                                    } else {
                                    }
                                }
                            }
                            l132 = ops::i32_add(l132, 1i32);
                            continue 'blk_27;
                            break 'blk_27;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                    'blk_35: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            l171 = l87;
                            s_i32_0 = ops::i32_load(vm, 0, l171, 0u32)?;
                            l172 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l171, 4u32)?;
                            l173 = s_i32_0;
                            l174 = 0i32;
                            'blk_36: {
                                'blk_37: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l174, l173) != 0 {
                                        break 'blk_36;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l172, ops::i32_mul(l174, 8i32)), 0u32)?;
                                    l175 = s_i64_0;
                                    'blk_38: {
                                        l176 = l0;
                                        l177 = l175;
                                        s_i32_1 = ops::i32_load(vm, 0, l176, 4u32)?;
                                        'blk_39: {
                                            if ops::i64_lt_u(l177, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l178 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l176, l177, host)?;
                                                l179 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                l180 = s_i32_0;
                                                ops::i32_store8(vm, 0, l180, 0u32, l178)?;
                                                ops::i32_store(vm, 0, l180, 4u32, l179)?;
                                                s_i32_0 = l180;
                                            } else {
                                                l181 = 0i32;
                                                l182 = 0i32;
                                                l183 = 0i32;
                                                l184 = 0i32;
                                                l185 = 0i32;
                                                l186 = 0i32;
                                                l187 = 0i32;
                                                l188 = 0i64;
                                                l189 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l190 = s_i32_0;
                                                ops::i64_store(vm, 0, l190, 0u32, l188)?;
                                                ops::i64_store(vm, 0, l190, 8u32, l189)?;
                                                l191 = l190;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l192 = s_i32_0;
                                                ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                                ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                                l193 = l192;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l194 = s_i32_0;
                                                ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                                                ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                                                l195 = l194;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l196 = s_i32_0;
                                                ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                                                ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                                                l197 = l196;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l198 = s_i32_0;
                                                ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                                                ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                                                l199 = l198;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l200 = s_i32_0;
                                                ops::i32_store(vm, 0, l200, 0u32, ops::i32_add(l200, 16i32))?;
                                                ops::i32_store(vm, 0, l200, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l200, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l200, 12u32, 1i32)?;
                                                l201 = l200;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l202 = s_i32_0;
                                                ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                                                ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                                                l203 = l202;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l204 = s_i32_0;
                                                ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                                                ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                                                l205 = l204;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l206 = s_i32_0;
                                                ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                                                ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                                                l207 = l206;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                l208 = s_i32_0;
                                                ops::i32_store8(vm, 0, l208, 0u32, l182)?;
                                                ops::i32_store8(vm, 0, l208, 1u32, l183)?;
                                                ops::i32_store8(vm, 0, l208, 2u32, l184)?;
                                                ops::i32_store8(vm, 0, l208, 3u32, l185)?;
                                                ops::i32_store8(vm, 0, l208, 4u32, l186)?;
                                                ops::i32_store8(vm, 0, l208, 5u32, l187)?;
                                                ops::i32_store(vm, 0, l208, 8u32, l191)?;
                                                ops::i32_store(vm, 0, l208, 12u32, l193)?;
                                                ops::i32_store(vm, 0, l208, 16u32, l195)?;
                                                ops::i32_store(vm, 0, l208, 20u32, l197)?;
                                                ops::i32_store(vm, 0, l208, 24u32, l199)?;
                                                ops::i32_store(vm, 0, l208, 28u32, l201)?;
                                                ops::i32_store(vm, 0, l208, 32u32, l203)?;
                                                ops::i32_store(vm, 0, l208, 36u32, l205)?;
                                                ops::i32_store(vm, 0, l208, 40u32, l207)?;
                                                l209 = l208;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                l210 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l210, 0u32, l181)?;
                                                ops::i32_store(vm, 0, l210, 4u32, l209)?;
                                                s_i32_0 = l210;
                                            }
                                        }
                                        l211 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l211, 0u32)?;
                                        'blk_40: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l211, 4u32)?;
                                                l212 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, l212, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l174 = ops::i32_add(l174, 1i32);
                                    continue 'blk_37;
                                    break 'blk_37;
                                }
                            }
                        } else {
                            'blk_41: {
                                if ops::i64_eq(l127, -1i64) != 0 {
                                    'blk_42: {
                                        if ops::i64_ne(l128, -1i64) != 0 {
                                            s_i64_0 = l128;
                                        } else {
                                            s_i64_0 = l6;
                                        }
                                    }
                                    l127 = s_i64_0;
                                } else {
                                }
                            }
                            l213 = l0;
                            l214 = l127;
                            s_i32_1 = ops::i32_load(vm, 0, l213, 4u32)?;
                            'blk_43: {
                                if ops::i64_lt_u(l214, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l215 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l213, l214, host)?;
                                    l216 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l217 = s_i32_0;
                                    ops::i32_store8(vm, 0, l217, 0u32, l215)?;
                                    ops::i32_store(vm, 0, l217, 4u32, l216)?;
                                    s_i32_0 = l217;
                                } else {
                                    l218 = 0i32;
                                    l219 = 0i32;
                                    l220 = 0i32;
                                    l221 = 0i32;
                                    l222 = 0i32;
                                    l223 = 0i32;
                                    l224 = 0i32;
                                    l225 = 0i64;
                                    l226 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l227 = s_i32_0;
                                    ops::i64_store(vm, 0, l227, 0u32, l225)?;
                                    ops::i64_store(vm, 0, l227, 8u32, l226)?;
                                    l228 = l227;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l229 = s_i32_0;
                                    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
                                    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
                                    l230 = l229;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l231 = s_i32_0;
                                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                                    l232 = l231;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l233 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
                                    ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
                                    l234 = l233;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l235 = s_i32_0;
                                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                                    ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                                    l236 = l235;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l237 = s_i32_0;
                                    ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                                    ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                                    l238 = l237;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l239 = s_i32_0;
                                    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                                    ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                                    l240 = l239;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l241 = s_i32_0;
                                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                                    ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                                    l242 = l241;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l243 = s_i32_0;
                                    ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                                    ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                                    l244 = l243;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                    l245 = s_i32_0;
                                    ops::i32_store8(vm, 0, l245, 0u32, l219)?;
                                    ops::i32_store8(vm, 0, l245, 1u32, l220)?;
                                    ops::i32_store8(vm, 0, l245, 2u32, l221)?;
                                    ops::i32_store8(vm, 0, l245, 3u32, l222)?;
                                    ops::i32_store8(vm, 0, l245, 4u32, l223)?;
                                    ops::i32_store8(vm, 0, l245, 5u32, l224)?;
                                    ops::i32_store(vm, 0, l245, 8u32, l228)?;
                                    ops::i32_store(vm, 0, l245, 12u32, l230)?;
                                    ops::i32_store(vm, 0, l245, 16u32, l232)?;
                                    ops::i32_store(vm, 0, l245, 20u32, l234)?;
                                    ops::i32_store(vm, 0, l245, 24u32, l236)?;
                                    ops::i32_store(vm, 0, l245, 28u32, l238)?;
                                    ops::i32_store(vm, 0, l245, 32u32, l240)?;
                                    ops::i32_store(vm, 0, l245, 36u32, l242)?;
                                    ops::i32_store(vm, 0, l245, 40u32, l244)?;
                                    l246 = l245;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l247 = s_i32_0;
                                    ops::i32_store8(vm, 0, l247, 0u32, l218)?;
                                    ops::i32_store(vm, 0, l247, 4u32, l246)?;
                                    s_i32_0 = l247;
                                }
                            }
                            l248 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l248, 0u32)?;
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l248, 4u32)?;
                                    l249 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l250 = s_i32_0;
                                    l251 = l87;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                                    l252 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 4u32)?;
                                    l253 = s_i32_0;
                                    l254 = 0i32;
                                    'blk_45: {
                                        'blk_46: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l254, l253) != 0 {
                                                break 'blk_45;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l252, ops::i32_mul(l254, 8i32)), 0u32)?;
                                            l255 = s_i64_0;
                                            'blk_47: {
                                                'blk_48: {
                                                    if ops::i64_ne(l255, l127) != 0 {
                                                        l256 = l0;
                                                        l257 = l255;
                                                        s_i32_1 = ops::i32_load(vm, 0, l256, 4u32)?;
                                                        'blk_49: {
                                                            if ops::i64_lt_u(l257, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l258 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l256, l257, host)?;
                                                                l259 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l260 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l260, 0u32, l258)?;
                                                                ops::i32_store(vm, 0, l260, 4u32, l259)?;
                                                                s_i32_0 = l260;
                                                            } else {
                                                                l261 = 0i32;
                                                                l262 = 0i32;
                                                                l263 = 0i32;
                                                                l264 = 0i32;
                                                                l265 = 0i32;
                                                                l266 = 0i32;
                                                                l267 = 0i32;
                                                                l268 = 0i64;
                                                                l269 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l270 = s_i32_0;
                                                                ops::i64_store(vm, 0, l270, 0u32, l268)?;
                                                                ops::i64_store(vm, 0, l270, 8u32, l269)?;
                                                                l271 = l270;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l272 = s_i32_0;
                                                                ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
                                                                ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
                                                                l273 = l272;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l274 = s_i32_0;
                                                                ops::i32_store(vm, 0, l274, 0u32, ops::i32_add(l274, 16i32))?;
                                                                ops::i32_store(vm, 0, l274, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l274, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l274, 12u32, 1i32)?;
                                                                l275 = l274;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l276 = s_i32_0;
                                                                ops::i32_store(vm, 0, l276, 0u32, ops::i32_add(l276, 16i32))?;
                                                                ops::i32_store(vm, 0, l276, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l276, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l276, 12u32, 1i32)?;
                                                                l277 = l276;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l278 = s_i32_0;
                                                                ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
                                                                ops::i32_store(vm, 0, l278, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l278, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
                                                                l279 = l278;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l280 = s_i32_0;
                                                                ops::i32_store(vm, 0, l280, 0u32, ops::i32_add(l280, 16i32))?;
                                                                ops::i32_store(vm, 0, l280, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l280, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l280, 12u32, 1i32)?;
                                                                l281 = l280;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l282 = s_i32_0;
                                                                ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
                                                                ops::i32_store(vm, 0, l282, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l282, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
                                                                l283 = l282;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l284 = s_i32_0;
                                                                ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
                                                                ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
                                                                l285 = l284;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l286 = s_i32_0;
                                                                ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                                                                ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                                                                l287 = l286;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                                l288 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l288, 0u32, l262)?;
                                                                ops::i32_store8(vm, 0, l288, 1u32, l263)?;
                                                                ops::i32_store8(vm, 0, l288, 2u32, l264)?;
                                                                ops::i32_store8(vm, 0, l288, 3u32, l265)?;
                                                                ops::i32_store8(vm, 0, l288, 4u32, l266)?;
                                                                ops::i32_store8(vm, 0, l288, 5u32, l267)?;
                                                                ops::i32_store(vm, 0, l288, 8u32, l271)?;
                                                                ops::i32_store(vm, 0, l288, 12u32, l273)?;
                                                                ops::i32_store(vm, 0, l288, 16u32, l275)?;
                                                                ops::i32_store(vm, 0, l288, 20u32, l277)?;
                                                                ops::i32_store(vm, 0, l288, 24u32, l279)?;
                                                                ops::i32_store(vm, 0, l288, 28u32, l281)?;
                                                                ops::i32_store(vm, 0, l288, 32u32, l283)?;
                                                                ops::i32_store(vm, 0, l288, 36u32, l285)?;
                                                                ops::i32_store(vm, 0, l288, 40u32, l287)?;
                                                                vm.deduct_1(host)?;
                                                                l289 = l288;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l290 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l290, 0u32, l261)?;
                                                                ops::i32_store(vm, 0, l290, 4u32, l289)?;
                                                                s_i32_0 = l290;
                                                            }
                                                        }
                                                        l291 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l291, 0u32)?;
                                                        'blk_50: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l291, 4u32)?;
                                                                l292 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l250, l292, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                            }
                                            l254 = ops::i32_add(l254, 1i32);
                                            continue 'blk_46;
                                            break 'blk_46;
                                        }
                                    }
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l250, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l249, s_i32_2, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, s_i32_1, host)?;
                                } else {
                                }
                            }
                        }
                    }
                }
            }
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l293 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l293);
    }

    #[inline(never)]
    pub fn f_33b16f4c237f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l5 = s_i32_0;
            l6 = l4;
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l10, host)?;
                        l5 = s_i32_0;
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
                    l15 = s_i32_0;
                    'blk_7: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l15, host)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l15, host)?;
                                l3 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l16 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_11: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l21, host)?;
                'blk_12: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l21, host)?;
                        l3 = s_i32_0;
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l22 = l3;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_90bb2b4df63e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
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
    let mut l125: i64 = 0i64;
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
    let mut l157: i64 = 0i64;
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
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l4, host)?;
                l4 = s_i32_0;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
            l14 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l4, host)?;
                l4 = s_i32_0;
            }
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l15 = s_i32_0;
    l16 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load(vm, 0, l20, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l20, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l4, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l20, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, s_i32_2, l21, l22, host)?;
                l23 = s_i32_0;
                l24 = l20;
                l25 = l21;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l26 = s_i32_1;
                vm.memory_copy(0, 0, l26, l24, 44i32, host)?;
                ops::i32_store(vm, 0, l26, 24u32, l25)?;
                l27 = l26;
                l28 = l23;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l29 = s_i32_1;
                vm.memory_copy(0, 0, l29, l27, 44i32, host)?;
                ops::i32_store(vm, 0, l29, 40u32, l28)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l15, l29, host)?;
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l31 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l30, host)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, 0i32, l31, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l34 = s_i32_0;
    l35 = 0i64;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l35, l31)) != 0 {
                break 'blk_10;
            }
            l36 = -1i64;
            l37 = 0i64;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l37, l31)) != 0 {
                        break 'blk_12;
                    }
                    l38 = l37;
                    s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l38, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l39 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l38, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
                            ops::i32_store8(vm, 0, l41, 1u32, l40)?;
                            s_i32_0 = l41;
                        } else {
                            l42 = 0i32;
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l44, 1u32, l43)?;
                            s_i32_0 = l44;
                        }
                    }
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 1u32)?;
                            l46 = s_i32_0;
                            s_i32_0 = l46;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l47 = s_i32_0;
                    'blk_16: {
                        if ops::i32_eqz(l47) != 0 {
                            l48 = 1i32;
                            l49 = l32;
                            l50 = l37;
                            s_i32_1 = ops::i32_load(vm, 0, l49, 4u32)?;
                            'blk_17: {
                                if ops::i64_lt_u(l50, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l51 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l49, l50, host)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                    s_i32_0 = l53;
                                } else {
                                    l54 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                    l56 = l55;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store8(vm, 0, l57, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                    s_i32_0 = l57;
                                }
                            }
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                    l59 = s_i32_0;
                                    l60 = l59;
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                                    l61 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                                    l62 = s_i32_0;
                                    l63 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l63, l62) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l61, ops::i32_mul(l63, 8i32)), 0u32)?;
                                            l64 = s_i64_0;
                                            'blk_21: {
                                                l65 = l64;
                                                s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                                                'blk_22: {
                                                    if ops::i64_lt_u(l65, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l66 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l65, host)?;
                                                        l67 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l68 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l68, 0u32, l66)?;
                                                        ops::i32_store8(vm, 0, l68, 1u32, l67)?;
                                                        s_i32_0 = l68;
                                                    } else {
                                                        l69 = 0i32;
                                                        l70 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l71 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l71, 0u32, l69)?;
                                                        ops::i32_store8(vm, 0, l71, 1u32, l70)?;
                                                        s_i32_0 = l71;
                                                    }
                                                }
                                                l72 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                                                'blk_23: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l72, 1u32)?;
                                                        l73 = s_i32_0;
                                                        s_i32_0 = l73;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l74 = s_i32_0;
                                                'blk_24: {
                                                    if ops::i32_eqz(l74) != 0 {
                                                        l48 = 0i32;
                                                        break 'blk_19;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l63 = ops::i32_add(l63, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_25: {
                                if l48 != 0 {
                                    l36 = l37;
                                    break 'blk_12;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l37 = ops::i64_add(l37, 1i64);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            'blk_26: {
                if ops::i64_eq(l36, -1i64) != 0 {
                    l75 = 0i64;
                    'blk_27: {
                        'blk_28: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l75, l31)) != 0 {
                                break 'blk_27;
                            }
                            l76 = l75;
                            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                            'blk_29: {
                                if ops::i64_lt_u(l76, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l77 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l76, host)?;
                                    l78 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store8(vm, 0, l79, 0u32, l77)?;
                                    ops::i32_store8(vm, 0, l79, 1u32, l78)?;
                                    s_i32_0 = l79;
                                } else {
                                    l80 = 0i32;
                                    l81 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                                    ops::i32_store8(vm, 0, l82, 1u32, l81)?;
                                    s_i32_0 = l82;
                                }
                            }
                            l83 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 1u32)?;
                                    l84 = s_i32_0;
                                    s_i32_0 = l84;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l85 = s_i32_0;
                            l86 = l30;
                            l87 = l75;
                            s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                            'blk_31: {
                                if ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l88 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l86, l87, host)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                    s_i32_0 = l90;
                                } else {
                                    l91 = 0i32;
                                    l92 = 0i32;
                                    l93 = 0i32;
                                    l94 = 0i32;
                                    l95 = 0i32;
                                    l96 = 0i32;
                                    l97 = 0i32;
                                    l98 = 0i64;
                                    l99 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l100 = s_i32_0;
                                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                    l101 = l100;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    l103 = l102;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    l105 = l104;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    l107 = l106;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                    l109 = l108;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l110 = s_i32_0;
                                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                                    l111 = l110;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                    l113 = l112;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l114 = s_i32_0;
                                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                                    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                                    l115 = l114;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l116 = s_i32_0;
                                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                                    l117 = l116;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i32_store8(vm, 0, l118, 0u32, l92)?;
                                    ops::i32_store8(vm, 0, l118, 1u32, l93)?;
                                    ops::i32_store8(vm, 0, l118, 2u32, l94)?;
                                    ops::i32_store8(vm, 0, l118, 3u32, l95)?;
                                    ops::i32_store8(vm, 0, l118, 4u32, l96)?;
                                    ops::i32_store8(vm, 0, l118, 5u32, l97)?;
                                    ops::i32_store(vm, 0, l118, 8u32, l101)?;
                                    ops::i32_store(vm, 0, l118, 12u32, l103)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l118, 16u32, l105)?;
                                    ops::i32_store(vm, 0, l118, 20u32, l107)?;
                                    ops::i32_store(vm, 0, l118, 24u32, l109)?;
                                    ops::i32_store(vm, 0, l118, 28u32, l111)?;
                                    ops::i32_store(vm, 0, l118, 32u32, l113)?;
                                    ops::i32_store(vm, 0, l118, 36u32, l115)?;
                                    ops::i32_store(vm, 0, l118, 40u32, l117)?;
                                    l119 = l118;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store8(vm, 0, l120, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l120, 4u32, l119)?;
                                    s_i32_0 = l120;
                                }
                            }
                            l121 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                                    l122 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l123 = s_i32_0;
                            'blk_33: {
                                if ops::i32_eqz(l85) != 0 {
                                    s_i32_0 = l123;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l36 = l75;
                                    break 'blk_27;
                                } else {
                                }
                            }
                            l75 = ops::i64_add(l75, 1i64);
                            continue 'blk_28;
                            break 'blk_28;
                        }
                    }
                } else {
                }
            }
            'blk_35: {
                if ops::i64_eq(l36, -1i64) != 0 {
                    l124 = 0i64;
                    'blk_36: {
                        'blk_37: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l124, l31)) != 0 {
                                break 'blk_36;
                            }
                            l125 = l124;
                            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                            'blk_38: {
                                if ops::i64_lt_u(l125, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l126 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l125, host)?;
                                    l127 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l128 = s_i32_0;
                                    ops::i32_store8(vm, 0, l128, 0u32, l126)?;
                                    ops::i32_store8(vm, 0, l128, 1u32, l127)?;
                                    s_i32_0 = l128;
                                } else {
                                    l129 = 0i32;
                                    l130 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l131, 1u32, l130)?;
                                    s_i32_0 = l131;
                                }
                            }
                            l132 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 1u32)?;
                                    l133 = s_i32_0;
                                    s_i32_0 = l133;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l134 = s_i32_0;
                            'blk_40: {
                                if ops::i32_eqz(l134) != 0 {
                                    l36 = l124;
                                    break 'blk_36;
                                } else {
                                }
                            }
                            l124 = ops::i64_add(l124, 1i64);
                            continue 'blk_37;
                            break 'blk_37;
                        }
                    }
                } else {
                }
            }
            'blk_41: {
                if ops::i64_eq(l36, -1i64) != 0 {
                    break 'blk_10;
                } else {
                }
            }
            l135 = l36;
            l136 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
            'blk_42: {
                if ops::i64_lt_u(l135, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l33, l135, l136, host)?;
                    l137 = 1i32;
                    l138 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l139 = s_i32_0;
                    ops::i32_store8(vm, 0, l139, 0u32, l137)?;
                    ops::i32_store8(vm, 0, l139, 1u32, l138)?;
                    s_i32_0 = l139;
                } else {
                    l140 = 0i32;
                    l141 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l142 = s_i32_0;
                    ops::i32_store8(vm, 0, l142, 0u32, l140)?;
                    ops::i32_store8(vm, 0, l142, 1u32, l141)?;
                    s_i32_0 = l142;
                }
            }
            l143 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
            'blk_43: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l143, 1u32)?;
                    l144 = s_i32_0;
                }
            }
            l145 = l30;
            l146 = l36;
            s_i32_1 = ops::i32_load(vm, 0, l145, 4u32)?;
            'blk_44: {
                if ops::i64_lt_u(l146, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l147 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l145, l146, host)?;
                    l148 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l149 = s_i32_0;
                    ops::i32_store8(vm, 0, l149, 0u32, l147)?;
                    ops::i32_store(vm, 0, l149, 4u32, l148)?;
                    s_i32_0 = l149;
                } else {
                    l150 = 0i32;
                    l151 = 0i32;
                    l152 = 0i32;
                    l153 = 0i32;
                    l154 = 0i32;
                    l155 = 0i32;
                    l156 = 0i32;
                    l157 = 0i64;
                    l158 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l159 = s_i32_0;
                    ops::i64_store(vm, 0, l159, 0u32, l157)?;
                    ops::i64_store(vm, 0, l159, 8u32, l158)?;
                    l160 = l159;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                    ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                    l162 = l161;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l163 = s_i32_0;
                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                    l164 = l163;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l165 = s_i32_0;
                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                    ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                    l166 = l165;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                    l168 = l167;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    l170 = l169;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                    l172 = l171;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l173 = s_i32_0;
                    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                    l174 = l173;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l175 = s_i32_0;
                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                    l176 = l175;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l177 = s_i32_0;
                    ops::i32_store8(vm, 0, l177, 0u32, l151)?;
                    ops::i32_store8(vm, 0, l177, 1u32, l152)?;
                    ops::i32_store8(vm, 0, l177, 2u32, l153)?;
                    ops::i32_store8(vm, 0, l177, 3u32, l154)?;
                    ops::i32_store8(vm, 0, l177, 4u32, l155)?;
                    ops::i32_store8(vm, 0, l177, 5u32, l156)?;
                    ops::i32_store(vm, 0, l177, 8u32, l160)?;
                    ops::i32_store(vm, 0, l177, 12u32, l162)?;
                    ops::i32_store(vm, 0, l177, 16u32, l164)?;
                    ops::i32_store(vm, 0, l177, 20u32, l166)?;
                    ops::i32_store(vm, 0, l177, 24u32, l168)?;
                    ops::i32_store(vm, 0, l177, 28u32, l170)?;
                    ops::i32_store(vm, 0, l177, 32u32, l172)?;
                    ops::i32_store(vm, 0, l177, 36u32, l174)?;
                    ops::i32_store(vm, 0, l177, 40u32, l176)?;
                    l178 = l177;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l179 = s_i32_0;
                    ops::i32_store8(vm, 0, l179, 0u32, l150)?;
                    ops::i32_store(vm, 0, l179, 4u32, l178)?;
                    s_i32_0 = l179;
                }
            }
            l180 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l180, 0u32)?;
            'blk_45: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l180, 4u32)?;
                    l181 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l181, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l34, s_i32_1, host)?;
                } else {
                }
            }
            l35 = ops::i64_add(l35, 1i64);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l34, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l34, host)?;
    l182 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l182);
    }

    #[inline(never)]
    pub fn f_d018894c76ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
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
    l17 = 1114698i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = 1114112i64;
    l21 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_6;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, 1i32, l19, 1i32, l1, 0i32, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l25 = l24;
            l26 = 0i32;
            l27 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l25)?;
            ops::i32_store8(vm, 0, l29, 4u32, l26)?;
            ops::i32_store8(vm, 0, l29, 5u32, l27)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l35, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l36 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l36, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l36, host)?;
                        l37 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l38 = l24;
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
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l43);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l44 = l24;
                                l45 = 1i32;
                                l46 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                                ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                                l48 = l47;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l49 = s_i32_0;
                                ops::i32_store(vm, 0, l49, 0u32, l44)?;
                                ops::i32_store8(vm, 0, l49, 4u32, l45)?;
                                ops::i32_store8(vm, 0, l49, 5u32, l46)?;
                                ops::i32_store(vm, 0, l49, 8u32, l48)?;
                                l50 = l49;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l50);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l35, 12u32)?;
                        l51 = 1114684i64;
                        l52 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l53 = s_i32_2;
                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l24, s_i32_1, l53, host)?;
                        l54 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l55 = l24;
                                l56 = 0i32;
                                l57 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l54, 12u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store(vm, 0, l59, 0u32, l55)?;
                                ops::i32_store8(vm, 0, l59, 4u32, l56)?;
                                ops::i32_store8(vm, 0, l59, 5u32, l57)?;
                                ops::i32_store(vm, 0, l59, 8u32, l58)?;
                                l60 = l59;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l60);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                        l61 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                        l62 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                        l63 = s_i32_0;
                        l64 = 0i32;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l64, l63) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                                l65 = s_i32_0;
                                'blk_14: {
                                    s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l66 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l66, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l66, host)?;
                                            l67 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
                                            l24 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    l68 = l24;
                                                    l69 = 0i32;
                                                    l70 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                                                    l71 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l72 = s_i32_0;
                                                    ops::i32_store(vm, 0, l72, 0u32, l68)?;
                                                    ops::i32_store8(vm, 0, l72, 4u32, l69)?;
                                                    ops::i32_store8(vm, 0, l72, 5u32, l70)?;
                                                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                                                    l73 = l72;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l73);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                                                    l74 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                                    'blk_18: {
                                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                            l75 = 1114112i64;
                                                            l76 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l77 = s_i32_2;
                                                            ops::i64_store(vm, 0, l77, 0u32, l75)?;
                                                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l74, 0i64, l77, host)?;
                                                            l78 = 1114372i64;
                                                            l79 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l80 = s_i32_1;
                                                            ops::i64_store(vm, 0, l80, 0u32, l78)?;
                                                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l80, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l74, 0i64, host)?;
                                                            l81 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                                                            'blk_20: {
                                                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                                                                    l82 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
                                                                    l74 = s_i32_0;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                                                                    l83 = s_i32_0;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l74, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l84 = l24;
                                                            l85 = 1i32;
                                                            l86 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l87 = s_i32_0;
                                                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                                            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                                            l88 = l87;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l89 = s_i32_0;
                                                            ops::i32_store(vm, 0, l89, 0u32, l84)?;
                                                            ops::i32_store8(vm, 0, l89, 4u32, l85)?;
                                                            ops::i32_store8(vm, 0, l89, 5u32, l86)?;
                                                            ops::i32_store(vm, 0, l89, 8u32, l88)?;
                                                            l90 = l89;
                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                            return Ok(l90);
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
                                l64 = ops::i32_add(l64, 1i32);
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                    } else {
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l91 = l24;
    l92 = 1i32;
    l93 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, l91)?;
    ops::i32_store8(vm, 0, l96, 4u32, l92)?;
    ops::i32_store8(vm, 0, l96, 5u32, l93)?;
    ops::i32_store(vm, 0, l96, 8u32, l95)?;
    l97 = l96;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_a8b7481f3a02(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = 1114682i64;
    l7 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_3;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, l1, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114723i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    l17 = 1114683i64;
    l18 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    l21 = 1114726i64;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 16u32, l16)?;
    ops::i32_store(vm, 0, l25, 20u32, l20)?;
    ops::i32_store(vm, 0, l25, 24u32, l24)?;
    l26 = l25;
    l27 = l26;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l10, l1, l31, host)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l10 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l33 = l10;
                        l34 = 0i32;
                        l35 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                        l36 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, l33)?;
                        ops::i32_store8(vm, 0, l37, 4u32, l34)?;
                        ops::i32_store8(vm, 0, l37, 5u32, l35)?;
                        ops::i32_store(vm, 0, l37, 8u32, l36)?;
                        l38 = l37;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l38);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                l40 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                l41 = s_i32_0;
                l42 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l42, l41) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                        l43 = s_i32_0;
                        'blk_9: {
                            s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                            l10 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l45 = l44;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l46 = l44;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l46);
                                } else {
                                }
                            }
                        }
                        l42 = ops::i32_add(l42, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l47 = l10;
    l48 = 1i32;
    l49 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    l51 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, l47)?;
    ops::i32_store8(vm, 0, l52, 4u32, l48)?;
    ops::i32_store8(vm, 0, l52, 5u32, l49)?;
    ops::i32_store(vm, 0, l52, 8u32, l51)?;
    l53 = l52;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_b582a55a6775_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114696i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    l9 = 1114682i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l7;
    let __t2 = l8;
    let __t3 = l12;
    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_b582a55a6775(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b582a55a6775_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c3eda34473ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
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
    let mut l60: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l2, 1i64) != 0 {
            l3 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, l0, host)?;
    l5 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_2;
            }
            l6 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l7 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                    ops::i32_store(vm, 0, l9, 4u32, l8)?;
                    s_i32_0 = l9;
                } else {
                    l10 = 0i32;
                    l11 = 0i64;
                    l12 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    l14 = l13;
                    l15 = 0i64;
                    l16 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    l27 = 0i32;
                    l28 = 0i32;
                    l29 = 0i32;
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l14)?;
                    ops::i32_store(vm, 0, l35, 4u32, l18)?;
                    ops::i32_store(vm, 0, l35, 8u32, l22)?;
                    ops::i32_store(vm, 0, l35, 12u32, l26)?;
                    ops::i32_store8(vm, 0, l35, 16u32, l27)?;
                    ops::i32_store8(vm, 0, l35, 17u32, l28)?;
                    ops::i32_store8(vm, 0, l35, 18u32, l29)?;
                    ops::i32_store8(vm, 0, l35, 19u32, l30)?;
                    ops::i32_store(vm, 0, l35, 20u32, l32)?;
                    ops::i32_store(vm, 0, l35, 24u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l10)?;
                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                    s_i32_0 = l37;
                }
            }
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                } else {
                    break 'blk_2;
                }
            }
            l40 = s_i32_0;
            l41 = l5;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l41, 0i64)) != 0 {
                        break 'blk_6;
                    }
                    l42 = ops::i64_sub(l41, 1i64);
                    l43 = l42;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l44 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l43, host)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                            s_i32_0 = l46;
                        } else {
                            l47 = 0i32;
                            l48 = 0i64;
                            l49 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            l52 = 0i64;
                            l53 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l54 = s_i32_0;
                            ops::i64_store(vm, 0, l54, 0u32, l52)?;
                            ops::i64_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            l56 = 0i64;
                            l57 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i64_store(vm, 0, l58, 0u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            l60 = 0i64;
                            l61 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i64_store(vm, 0, l62, 0u32, l60)?;
                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                            l63 = l62;
                            l64 = 0i32;
                            l65 = 0i32;
                            l66 = 0i32;
                            l67 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            l69 = l68;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                            l71 = l70;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, l51)?;
                            ops::i32_store(vm, 0, l72, 4u32, l55)?;
                            ops::i32_store(vm, 0, l72, 8u32, l59)?;
                            ops::i32_store(vm, 0, l72, 12u32, l63)?;
                            ops::i32_store8(vm, 0, l72, 16u32, l64)?;
                            ops::i32_store8(vm, 0, l72, 17u32, l65)?;
                            ops::i32_store8(vm, 0, l72, 18u32, l66)?;
                            ops::i32_store8(vm, 0, l72, 19u32, l67)?;
                            ops::i32_store(vm, 0, l72, 20u32, l69)?;
                            ops::i32_store(vm, 0, l72, 24u32, l71)?;
                            l73 = l72;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store8(vm, 0, l74, 0u32, l47)?;
                            ops::i32_store(vm, 0, l74, 4u32, l73)?;
                            s_i32_0 = l74;
                        }
                    }
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                            l76 = s_i32_0;
                            s_i32_0 = l76;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l77 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 16u32)?;
                    l78 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 16u32)?;
                    l79 = s_i32_0;
                    'blk_10: {
                        if l78 != 0 {
                            s_i32_0 = ops::i32_eqz(l79);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l78, l79) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l77, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l80 = s_i32_0;
                    'blk_13: {
                        if ops::i32_eqz(l80) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l81 = l41;
                    l82 = l77;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l4, l81, l82, host)?;
                            l83 = 1i32;
                            l84 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                            ops::i32_store8(vm, 0, l85, 1u32, l84)?;
                            s_i32_0 = l85;
                        } else {
                            l86 = 0i32;
                            l87 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store8(vm, 0, l88, 0u32, l86)?;
                            ops::i32_store8(vm, 0, l88, 1u32, l87)?;
                            s_i32_0 = l88;
                        }
                    }
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l89, 1u32)?;
                            l90 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l41 = l42;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l91 = l41;
            l92 = l40;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l91, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l4, l91, l92, host)?;
                    l93 = 1i32;
                    l94 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                    ops::i32_store8(vm, 0, l95, 1u32, l94)?;
                    s_i32_0 = l95;
                } else {
                    l96 = 0i32;
                    l97 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store8(vm, 0, l98, 0u32, l96)?;
                    ops::i32_store8(vm, 0, l98, 1u32, l97)?;
                    s_i32_0 = l98;
                }
            }
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l99, 1u32)?;
                    l100 = s_i32_0;
                    break 'blk_2;
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l101 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l101);
    }

    #[inline(never)]
    pub fn f_d59eb513b450(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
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
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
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
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 1114696i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_4;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = 1114707i64;
    l9 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_6;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l4, 0i32, l7, 1i32, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l12;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l13)?;
            ops::i32_store8(vm, 0, l18, 4u32, l14)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                l27 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                l28 = s_i32_0;
                l29 = 0i32;
                l30 = 0i64;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_5;
                        }
                        l31 = l30;
                        s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                        'blk_7: {
                            if ops::i64_lt_u(l31, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l32 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l21, l31, host)?;
                                l33 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l34 = s_i32_0;
                                ops::i32_store8(vm, 0, l34, 0u32, l32)?;
                                ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                s_i32_0 = l34;
                            } else {
                                l35 = 0i32;
                                l36 = 0i64;
                                l37 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l38 = s_i32_0;
                                ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                l39 = l38;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l40 = s_i32_0;
                                ops::i32_store8(vm, 0, l40, 0u32, l35)?;
                                ops::i32_store(vm, 0, l40, 4u32, l39)?;
                                s_i32_0 = l40;
                            }
                        }
                        l41 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                                l42 = s_i32_0;
                                s_i32_0 = l42;
                            } else {
                                break 'blk_5;
                            }
                        }
                        l43 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l28, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                l29 = 1i32;
                                break 'blk_5;
                            } else {
                            }
                        }
                        l30 = ops::i64_add(l30, 1i64);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                'blk_10: {
                    if l29 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l21, l28, host)?;
                l44 = 1114722i64;
                l45 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l46 = s_i32_2;
                ops::i64_store(vm, 0, l46, 0u32, l44)?;
                ops::i64_store(vm, 0, l46, 8u32, l45)?;
                s_i32_4 = ops::i32_load(vm, 0, l26, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_4, host)?;
                l47 = 1114112i64;
                l48 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l49 = s_i32_6;
                ops::i64_store(vm, 0, l49, 0u32, l47)?;
                ops::i64_store(vm, 0, l49, 8u32, l48)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l12, 1i32, l46, 1i32, s_i32_4, 0i32, l49, host)?;
                l50 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l51 = l12;
                        l52 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l53 = s_i32_0;
                        ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                        ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                        l54 = l53;
                        s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                        l55 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l56 = s_i32_0;
                        ops::i32_store(vm, 0, l56, 0u32, l51)?;
                        ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                        ops::i32_store(vm, 0, l56, 8u32, l54)?;
                        ops::i32_store(vm, 0, l56, 12u32, l55)?;
                        l57 = l56;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l57);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                'blk_12: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                l58 = s_i32_0;
                l59 = 0i64;
                s_i32_1 = ops::i32_load(vm, 0, l58, 4u32)?;
                'blk_13: {
                    if ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l60 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l58, l59, host)?;
                        l61 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l62 = s_i32_0;
                        ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                        ops::i32_store(vm, 0, l62, 4u32, l61)?;
                        s_i32_0 = l62;
                    } else {
                        l63 = 0i32;
                        l64 = 0i64;
                        l65 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l66 = s_i32_0;
                        ops::i64_store(vm, 0, l66, 0u32, l64)?;
                        ops::i64_store(vm, 0, l66, 8u32, l65)?;
                        l67 = l66;
                        l68 = 0i64;
                        l69 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l70 = s_i32_0;
                        ops::i64_store(vm, 0, l70, 0u32, l68)?;
                        ops::i64_store(vm, 0, l70, 8u32, l69)?;
                        l71 = l70;
                        l72 = 0i64;
                        l73 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l74 = s_i32_0;
                        ops::i64_store(vm, 0, l74, 0u32, l72)?;
                        ops::i64_store(vm, 0, l74, 8u32, l73)?;
                        l75 = l74;
                        l76 = 0i64;
                        l77 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l78 = s_i32_0;
                        ops::i64_store(vm, 0, l78, 0u32, l76)?;
                        ops::i64_store(vm, 0, l78, 8u32, l77)?;
                        l79 = l78;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l80 = s_i32_0;
                        ops::i32_store(vm, 0, l80, 0u32, l67)?;
                        ops::i32_store(vm, 0, l80, 4u32, l71)?;
                        ops::i32_store(vm, 0, l80, 8u32, l75)?;
                        ops::i32_store(vm, 0, l80, 12u32, l79)?;
                        l81 = l80;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l82 = s_i32_0;
                        ops::i32_store8(vm, 0, l82, 0u32, l63)?;
                        ops::i32_store(vm, 0, l82, 4u32, l81)?;
                        s_i32_0 = l82;
                    }
                }
                l83 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                        l84 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l84, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l85 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l85, host)?;
                'blk_15: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, l85, host)?;
                l86 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        vm.deduct_1(host)?;
                        l87 = l12;
                        l88 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l89 = s_i32_0;
                        ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                        ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                        l90 = l89;
                        s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                        l91 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l92 = s_i32_0;
                        ops::i32_store(vm, 0, l92, 0u32, l87)?;
                        ops::i32_store8(vm, 0, l92, 4u32, l88)?;
                        ops::i32_store(vm, 0, l92, 8u32, l90)?;
                        ops::i32_store(vm, 0, l92, 12u32, l91)?;
                        l93 = l92;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l93);
                    } else {
                    }
                }
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                l94 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                'blk_18: {
                    if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l95 = 1114112i64;
                        l96 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l97 = s_i32_2;
                        ops::i64_store(vm, 0, l97, 0u32, l95)?;
                        ops::i64_store(vm, 0, l97, 8u32, l96)?;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l94, 0i64, l97, host)?;
                        l98 = 1114414i64;
                        l99 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l100 = s_i32_1;
                        ops::i64_store(vm, 0, l100, 0u32, l98)?;
                        ops::i64_store(vm, 0, l100, 8u32, l99)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l100, host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_19: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l101 = 1114112i64;
                l102 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l103 = s_i32_2;
                ops::i64_store(vm, 0, l103, 0u32, l101)?;
                ops::i64_store(vm, 0, l103, 8u32, l102)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l94, 1i64, l103, host)?;
                l104 = s_i32_0;
                l105 = 1114112i64;
                l106 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l107 = s_i32_2;
                ops::i64_store(vm, 0, l107, 0u32, l105)?;
                ops::i64_store(vm, 0, l107, 8u32, l106)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l94, 2i64, l107, host)?;
                l108 = s_i32_0;
                l109 = l27;
                l110 = l28;
                l111 = l104;
                l112 = l108;
                l113 = 0i32;
                l114 = 0i32;
                l115 = 0i32;
                l116 = 0i32;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l117 = s_i32_1;
                ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                l118 = l117;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l119 = s_i32_1;
                ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                l120 = l119;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                l121 = s_i32_1;
                ops::i32_store(vm, 0, l121, 0u32, l109)?;
                ops::i32_store(vm, 0, l121, 4u32, l110)?;
                ops::i32_store(vm, 0, l121, 8u32, l111)?;
                ops::i32_store(vm, 0, l121, 12u32, l112)?;
                ops::i32_store8(vm, 0, l121, 16u32, l113)?;
                ops::i32_store8(vm, 0, l121, 17u32, l114)?;
                ops::i32_store8(vm, 0, l121, 18u32, l115)?;
                ops::i32_store8(vm, 0, l121, 19u32, l116)?;
                ops::i32_store(vm, 0, l121, 20u32, l118)?;
                ops::i32_store(vm, 0, l121, 24u32, l120)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l20, l121, host)?;
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l122 = l12;
    l123 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l20, host)?;
    l124 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l126 = l125;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l127 = s_i32_0;
    ops::i32_store(vm, 0, l127, 0u32, l122)?;
    ops::i32_store8(vm, 0, l127, 4u32, l123)?;
    ops::i32_store(vm, 0, l127, 8u32, l124)?;
    ops::i32_store(vm, 0, l127, 12u32, l126)?;
    l128 = l127;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l128);
    }

    #[inline(never)]
    pub fn f_c263bc7ef5af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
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
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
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
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i64 = 0i64;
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
                                l75 = 1114392i64;
                                l76 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l77 = s_i32_2;
                                ops::i64_store(vm, 0, l77, 0u32, l75)?;
                                ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l13, s_i32_1, l77, 1i32, host)?;
                                l78 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
                                'blk_24: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l79 = l13;
                                        l80 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l81 = s_i32_0;
                                        ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                        ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                        l82 = l81;
                                        s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
                                        l83 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l84 = s_i32_0;
                                        ops::i32_store(vm, 0, l84, 0u32, l79)?;
                                        ops::i32_store8(vm, 0, l84, 4u32, l80)?;
                                        ops::i32_store(vm, 0, l84, 8u32, l82)?;
                                        ops::i32_store(vm, 0, l84, 12u32, l83)?;
                                        l85 = l84;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l85);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l78, 5u32)?;
                                l86 = s_i32_0;
                                'blk_25: {
                                    if ops::i32_eqz(l86) != 0 {
                                        s_i32_1 = ops::i32_load(vm, 0, l74, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l13, s_i32_1, host)?;
                                        l87 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
                                        l13 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l87, 4u32)?;
                                        'blk_26: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l88 = l13;
                                                l89 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l90 = s_i32_0;
                                                ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                                ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                                l91 = l90;
                                                s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
                                                l92 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l93 = s_i32_0;
                                                ops::i32_store(vm, 0, l93, 0u32, l88)?;
                                                ops::i32_store8(vm, 0, l93, 4u32, l89)?;
                                                ops::i32_store(vm, 0, l93, 8u32, l91)?;
                                                ops::i32_store(vm, 0, l93, 12u32, l92)?;
                                                l94 = l93;
                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                return Ok(l94);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l87, 5u32)?;
                                        l86 = s_i32_0;
                                    } else {
                                    }
                                }
                                'blk_27: {
                                    if l86 != 0 {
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
                    l95 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l96 = s_i32_0;
                            l97 = l95;
                            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                            l98 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                            l99 = s_i32_0;
                            l100 = 0i32;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l100, l99) != 0 {
                                        break 'blk_29;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l98, ops::i32_mul(l100, 4i32)), 0u32)?;
                                    l101 = s_i32_0;
                                    'blk_31: {
                                        s_i32_1 = ops::i32_load(vm, 0, l101, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l13, s_i32_1, host)?;
                                        l102 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
                                        l13 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l102, 4u32)?;
                                        'blk_32: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l103 = l13;
                                                l104 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l105 = s_i32_0;
                                                ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                                ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                                l106 = l105;
                                                s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
                                                l107 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l108 = s_i32_0;
                                                ops::i32_store(vm, 0, l108, 0u32, l103)?;
                                                ops::i32_store8(vm, 0, l108, 4u32, l104)?;
                                                ops::i32_store(vm, 0, l108, 8u32, l106)?;
                                                ops::i32_store(vm, 0, l108, 12u32, l107)?;
                                                l109 = l108;
                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                return Ok(l109);
                                            } else {
                                            }
                                        }
                                        l110 = l101;
                                        s_i32_1 = ops::i32_load8_u(vm, 0, l102, 5u32)?;
                                        l111 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                        l112 = s_i32_1;
                                        vm.memory_copy(0, 0, l112, l110, 28i32, host)?;
                                        ops::i32_store8(vm, 0, l112, 16u32, l111)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l96, l112, host)?;
                                    }
                                    l100 = ops::i32_add(l100, 1i32);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l96, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                            l95 = s_i32_0;
                        } else {
                        }
                    }
                    l113 = l95;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 4u32)?;
                    l115 = s_i32_0;
                    l116 = 0i32;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l116, l115) != 0 {
                                break 'blk_33;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l114, ops::i32_mul(l116, 4i32)), 0u32)?;
                            l117 = s_i32_0;
                            'blk_35: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l13, l117, host)?;
                                l118 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l118, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l118, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                'blk_36: {
                                    if s_i32_0 != 0 {
                                        l119 = l13;
                                        l120 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l121 = s_i32_0;
                                        ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                                        ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                                        l122 = l121;
                                        s_i32_0 = ops::i32_load(vm, 0, l118, 12u32)?;
                                        l123 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l124 = s_i32_0;
                                        ops::i32_store(vm, 0, l124, 0u32, l119)?;
                                        ops::i32_store8(vm, 0, l124, 4u32, l120)?;
                                        ops::i32_store(vm, 0, l124, 8u32, l122)?;
                                        ops::i32_store(vm, 0, l124, 12u32, l123)?;
                                        l125 = l124;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l125);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l118, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 0i32, host)?;
                                'blk_37: {
                                    if s_i32_0 != 0 {
                                        break 'blk_35;
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l118, 8u32)?;
                                l126 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                                l127 = ops::i64_extend_i32_u(s_i32_0);
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l23, l126, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l126, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                l128 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l22, l128, host)?;
                                'blk_38: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                        l129 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l129, l126, host)?;
                                        l130 = l48;
                                        'blk_39: {
                                            'blk_40: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(1i32) != 0 {
                                                    break 'blk_39;
                                                }
                                                l131 = l130;
                                                s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                'blk_41: {
                                                    if ops::i64_lt_u(l131, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l132 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l26, l131, host)?;
                                                        l133 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l134 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l134, 0u32, l132)?;
                                                        ops::i64_store(vm, 0, l134, 8u32, l133)?;
                                                        s_i32_0 = l134;
                                                    } else {
                                                        l135 = 0i32;
                                                        l136 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l137 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l137, 0u32, l135)?;
                                                        ops::i64_store(vm, 0, l137, 8u32, l136)?;
                                                        s_i32_0 = l137;
                                                    }
                                                }
                                                l138 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                                                'blk_42: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l138, 8u32)?;
                                                        l139 = s_i64_0;
                                                        s_i64_0 = l139;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l140 = s_i64_0;
                                                'blk_43: {
                                                    if ops::i64_eq(l140, -1i64) != 0 {
                                                        break 'blk_39;
                                                    } else {
                                                    }
                                                }
                                                l141 = l140;
                                                s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                                                'blk_44: {
                                                    if ops::i64_lt_u(l141, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l142 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l23, l141, host)?;
                                                        l143 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l144 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l144, 0u32, l142)?;
                                                        ops::i32_store(vm, 0, l144, 4u32, l143)?;
                                                        s_i32_0 = l144;
                                                    } else {
                                                        l145 = 0i32;
                                                        l146 = 0i64;
                                                        l147 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l148 = s_i32_0;
                                                        ops::i64_store(vm, 0, l148, 0u32, l146)?;
                                                        ops::i64_store(vm, 0, l148, 8u32, l147)?;
                                                        l149 = l148;
                                                        l150 = 0i64;
                                                        l151 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l152 = s_i32_0;
                                                        ops::i64_store(vm, 0, l152, 0u32, l150)?;
                                                        ops::i64_store(vm, 0, l152, 8u32, l151)?;
                                                        l153 = l152;
                                                        l154 = 0i64;
                                                        l155 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l156 = s_i32_0;
                                                        ops::i64_store(vm, 0, l156, 0u32, l154)?;
                                                        ops::i64_store(vm, 0, l156, 8u32, l155)?;
                                                        l157 = l156;
                                                        l158 = 0i64;
                                                        l159 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l160 = s_i32_0;
                                                        ops::i64_store(vm, 0, l160, 0u32, l158)?;
                                                        ops::i64_store(vm, 0, l160, 8u32, l159)?;
                                                        l161 = l160;
                                                        l162 = 0i32;
                                                        l163 = 0i32;
                                                        l164 = 0i32;
                                                        l165 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l166 = s_i32_0;
                                                        ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                                                        ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                                                        l167 = l166;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l168 = s_i32_0;
                                                        ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                                                        ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                                                        l169 = l168;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l170 = s_i32_0;
                                                        ops::i32_store(vm, 0, l170, 0u32, l149)?;
                                                        ops::i32_store(vm, 0, l170, 4u32, l153)?;
                                                        ops::i32_store(vm, 0, l170, 8u32, l157)?;
                                                        ops::i32_store(vm, 0, l170, 12u32, l161)?;
                                                        ops::i32_store8(vm, 0, l170, 16u32, l162)?;
                                                        ops::i32_store8(vm, 0, l170, 17u32, l163)?;
                                                        ops::i32_store8(vm, 0, l170, 18u32, l164)?;
                                                        ops::i32_store8(vm, 0, l170, 19u32, l165)?;
                                                        ops::i32_store(vm, 0, l170, 20u32, l167)?;
                                                        ops::i32_store(vm, 0, l170, 24u32, l169)?;
                                                        l171 = l170;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l172 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l172, 0u32, l145)?;
                                                        ops::i32_store(vm, 0, l172, 4u32, l171)?;
                                                        s_i32_0 = l172;
                                                    }
                                                }
                                                l173 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l173, 0u32)?;
                                                'blk_45: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                                                        l174 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l129, l174, host)?;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l175 = l130;
                                                s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                'blk_46: {
                                                    if ops::i64_lt_u(l175, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l176 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l25, l175, host)?;
                                                        l177 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l178 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l178, 0u32, l176)?;
                                                        ops::i64_store(vm, 0, l178, 8u32, l177)?;
                                                        s_i32_0 = l178;
                                                    } else {
                                                        l179 = 0i32;
                                                        l180 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l181 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l181, 0u32, l179)?;
                                                        ops::i64_store(vm, 0, l181, 8u32, l180)?;
                                                        s_i32_0 = l181;
                                                    }
                                                }
                                                l182 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l182, 0u32)?;
                                                'blk_47: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l182, 8u32)?;
                                                        l183 = s_i64_0;
                                                        s_i64_0 = l183;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l130 = s_i64_0;
                                                continue 'blk_40;
                                                break 'blk_40;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l129, host)?;
                                        l184 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l184, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l185 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l184, 4u32)?;
                                        l186 = ops::i64_extend_i32_u(s_i32_0);
                                        'blk_48: {
                                            'blk_49: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(ops::i64_gt_u(l186, 0i64)) != 0 {
                                                    break 'blk_48;
                                                }
                                                l186 = ops::i64_sub(l186, 1i64);
                                                l187 = l184;
                                                l188 = l186;
                                                s_i32_1 = ops::i32_load(vm, 0, l187, 4u32)?;
                                                'blk_50: {
                                                    if ops::i64_lt_u(l188, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l189 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l187, l188, host)?;
                                                        l190 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l191 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l191, 0u32, l189)?;
                                                        ops::i32_store(vm, 0, l191, 4u32, l190)?;
                                                        s_i32_0 = l191;
                                                    } else {
                                                        l192 = 0i32;
                                                        l193 = 0i64;
                                                        l194 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l195 = s_i32_0;
                                                        ops::i64_store(vm, 0, l195, 0u32, l193)?;
                                                        ops::i64_store(vm, 0, l195, 8u32, l194)?;
                                                        l196 = l195;
                                                        l197 = 0i64;
                                                        l198 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l199 = s_i32_0;
                                                        ops::i64_store(vm, 0, l199, 0u32, l197)?;
                                                        ops::i64_store(vm, 0, l199, 8u32, l198)?;
                                                        l200 = l199;
                                                        l201 = 0i64;
                                                        l202 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l203 = s_i32_0;
                                                        ops::i64_store(vm, 0, l203, 0u32, l201)?;
                                                        ops::i64_store(vm, 0, l203, 8u32, l202)?;
                                                        l204 = l203;
                                                        l205 = 0i64;
                                                        l206 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l207 = s_i32_0;
                                                        ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                        ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                        l208 = l207;
                                                        l209 = 0i32;
                                                        l210 = 0i32;
                                                        l211 = 0i32;
                                                        l212 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l213 = s_i32_0;
                                                        ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
                                                        ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
                                                        l214 = l213;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l215 = s_i32_0;
                                                        ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
                                                        ops::i32_store(vm, 0, l215, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l215, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
                                                        l216 = l215;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l217 = s_i32_0;
                                                        ops::i32_store(vm, 0, l217, 0u32, l196)?;
                                                        ops::i32_store(vm, 0, l217, 4u32, l200)?;
                                                        ops::i32_store(vm, 0, l217, 8u32, l204)?;
                                                        ops::i32_store(vm, 0, l217, 12u32, l208)?;
                                                        ops::i32_store8(vm, 0, l217, 16u32, l209)?;
                                                        ops::i32_store8(vm, 0, l217, 17u32, l210)?;
                                                        ops::i32_store8(vm, 0, l217, 18u32, l211)?;
                                                        ops::i32_store8(vm, 0, l217, 19u32, l212)?;
                                                        ops::i32_store(vm, 0, l217, 20u32, l214)?;
                                                        ops::i32_store(vm, 0, l217, 24u32, l216)?;
                                                        l218 = l217;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l219 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l219, 0u32, l192)?;
                                                        ops::i32_store(vm, 0, l219, 4u32, l218)?;
                                                        s_i32_0 = l219;
                                                    }
                                                }
                                                l220 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l220, 0u32)?;
                                                'blk_51: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l220, 4u32)?;
                                                        l221 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l185, l221, host)?;
                                                    } else {
                                                    }
                                                }
                                                continue 'blk_49;
                                                break 'blk_49;
                                            }
                                        }
                                        l222 = l13;
                                        l223 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l185, host)?;
                                        l224 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l225 = s_i32_0;
                                        ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                                        ops::i32_store(vm, 0, l225, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l225, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                                        l226 = l225;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l227 = s_i32_0;
                                        ops::i32_store(vm, 0, l227, 0u32, l222)?;
                                        ops::i32_store8(vm, 0, l227, 4u32, l223)?;
                                        ops::i32_store(vm, 0, l227, 8u32, l224)?;
                                        ops::i32_store(vm, 0, l227, 12u32, l226)?;
                                        l228 = l227;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l228);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l126, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, s_i32_1, host)?;
                                l229 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l229, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l229, 4u32)?;
                                'blk_52: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l230 = l13;
                                        l231 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l232 = s_i32_0;
                                        ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
                                        ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
                                        l233 = l232;
                                        s_i32_0 = ops::i32_load(vm, 0, l229, 12u32)?;
                                        l234 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l235 = s_i32_0;
                                        ops::i32_store(vm, 0, l235, 0u32, l230)?;
                                        ops::i32_store8(vm, 0, l235, 4u32, l231)?;
                                        ops::i32_store(vm, 0, l235, 8u32, l233)?;
                                        ops::i32_store(vm, 0, l235, 12u32, l234)?;
                                        l236 = l235;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l236);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l229, 8u32)?;
                                l237 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l237, 0u32)?;
                                l238 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l237, 4u32)?;
                                l239 = s_i32_0;
                                l240 = 0i32;
                                'blk_53: {
                                    'blk_54: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l240, l239) != 0 {
                                            break 'blk_53;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l238, ops::i32_mul(l240, 4i32)), 0u32)?;
                                        l241 = s_i32_0;
                                        'blk_55: {
                                            l242 = 0i32;
                                            l243 = 0i64;
                                            'blk_56: {
                                                'blk_57: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l243, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                        break 'blk_56;
                                                    }
                                                    l244 = l243;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    'blk_58: {
                                                        if ops::i64_lt_u(l244, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l245 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l27, l244, host)?;
                                                            l246 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l247 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l247, 0u32, l245)?;
                                                            ops::i32_store(vm, 0, l247, 4u32, l246)?;
                                                            s_i32_0 = l247;
                                                        } else {
                                                            l248 = 0i32;
                                                            l249 = 0i64;
                                                            l250 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l251 = s_i32_0;
                                                            ops::i64_store(vm, 0, l251, 0u32, l249)?;
                                                            ops::i64_store(vm, 0, l251, 8u32, l250)?;
                                                            l252 = l251;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l253 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l253, 0u32, l248)?;
                                                            ops::i32_store(vm, 0, l253, 4u32, l252)?;
                                                            s_i32_0 = l253;
                                                        }
                                                    }
                                                    l254 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l254, 0u32)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l254, 4u32)?;
                                                            l255 = s_i32_0;
                                                            s_i32_0 = l255;
                                                        } else {
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l256 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l256, l241, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            l242 = 1i32;
                                                            break 'blk_56;
                                                        } else {
                                                        }
                                                    }
                                                    l243 = ops::i64_add(l243, 1i64);
                                                    continue 'blk_57;
                                                    break 'blk_57;
                                                }
                                            }
                                            'blk_61: {
                                                if ops::i32_eqz(l242) != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l241, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l241, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, l48, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l26, l127, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l240 = ops::i32_add(l240, 1i32);
                                        continue 'blk_54;
                                        break 'blk_54;
                                    }
                                }
                            }
                            l116 = ops::i32_add(l116, 1i32);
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
    l257 = l13;
    l258 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l259 = s_i32_0;
    ops::i32_store(vm, 0, l259, 0u32, ops::i32_add(l259, 16i32))?;
    ops::i32_store(vm, 0, l259, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l259, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l259, 12u32, 1i32)?;
    l260 = l259;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l261 = s_i32_0;
    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
    ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
    l262 = l261;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l263 = s_i32_0;
    ops::i32_store(vm, 0, l263, 0u32, l257)?;
    ops::i32_store8(vm, 0, l263, 4u32, l258)?;
    ops::i32_store(vm, 0, l263, 8u32, l260)?;
    ops::i32_store(vm, 0, l263, 12u32, l262)?;
    l264 = l263;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l264);
    }

    #[inline(never)]
    pub fn f_c27891288671(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l71: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 17u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = l11;
            l13 = 2i32;
            l14 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = l1;
            l19 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l20 = s_i32_0;
            vm.memory_copy(0, 0, l20, l18, 28i32, host)?;
            ops::i32_store8(vm, 0, l20, 17u32, l19)?;
            l21 = l20;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l23 = s_i32_0;
            vm.memory_copy(0, 0, l23, l21, 28i32, host)?;
            ops::i32_store8(vm, 0, l23, 18u32, l22)?;
            l24 = l23;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 5u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l26 = s_i32_0;
            vm.memory_copy(0, 0, l26, l24, 28i32, host)?;
            ops::i32_store8(vm, 0, l26, 19u32, l25)?;
            l27 = l26;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l29 = s_i32_0;
            vm.memory_copy(0, 0, l29, l27, 28i32, host)?;
            ops::i32_store(vm, 0, l29, 20u32, l28)?;
            l30 = l29;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l32 = s_i32_0;
            vm.memory_copy(0, 0, l32, l30, 28i32, host)?;
            ops::i32_store(vm, 0, l32, 24u32, l31)?;
            l33 = l32;
            l34 = l11;
            l35 = 1i32;
            l36 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l34)?;
            ops::i32_store8(vm, 0, l39, 4u32, l35)?;
            ops::i32_store(vm, 0, l39, 8u32, l36)?;
            ops::i32_store(vm, 0, l39, 12u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l40);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l11, s_i32_1, 1i32, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l42 = l11;
            l43 = 2i32;
            l44 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l42)?;
            ops::i32_store8(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l44)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l48 = l1;
            l49 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l50 = s_i32_0;
            vm.memory_copy(0, 0, l50, l48, 28i32, host)?;
            ops::i32_store8(vm, 0, l50, 17u32, l49)?;
            l51 = l50;
            l52 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l53 = s_i32_0;
            vm.memory_copy(0, 0, l53, l51, 28i32, host)?;
            ops::i32_store8(vm, 0, l53, 18u32, l52)?;
            l54 = l53;
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l56 = s_i32_0;
            vm.memory_copy(0, 0, l56, l54, 28i32, host)?;
            ops::i32_store(vm, 0, l56, 20u32, l55)?;
            l57 = l56;
            l58 = l11;
            l59 = 1i32;
            l60 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l58)?;
            ops::i32_store8(vm, 0, l63, 4u32, l59)?;
            ops::i32_store(vm, 0, l63, 8u32, l60)?;
            ops::i32_store(vm, 0, l63, 12u32, l62)?;
            l64 = l63;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l64);
        } else {
        }
    }
    l65 = l11;
    l66 = 0i32;
    l67 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l65)?;
    ops::i32_store8(vm, 0, l70, 4u32, l66)?;
    ops::i32_store(vm, 0, l70, 8u32, l67)?;
    ops::i32_store(vm, 0, l70, 12u32, l69)?;
    l71 = l70;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_8c29445a9d88(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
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
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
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
                            l28 = 1114414i64;
                            l29 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l30 = s_i32_1;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            l32 = l21;
                            l33 = l27;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l34 = s_i32_1;
                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                            ops::i32_store(vm, 0, l34, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l34, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l34, 16u32, l31)?;
                            ops::i32_store(vm, 0, l34, 20u32, l32)?;
                            ops::i32_store(vm, 0, l34, 24u32, l33)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l34, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l36 = l4;
                                    l37 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                                    l39 = l38;
                                    s_i32_0 = ops::i32_load(vm, 0, l35, 12u32)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store(vm, 0, l41, 0u32, l36)?;
                                    ops::i32_store8(vm, 0, l41, 4u32, l37)?;
                                    ops::i32_store(vm, 0, l41, 8u32, l39)?;
                                    ops::i32_store(vm, 0, l41, 12u32, l40)?;
                                    l42 = l41;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l42);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                            l45 = s_i32_0;
                            l46 = 0i32;
                            'blk_9: {
                                'blk_10: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l46, l45) != 0 {
                                        break 'blk_9;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l44, ops::i32_mul(l46, 4i32)), 0u32)?;
                                    l47 = s_i32_0;
                                    'blk_11: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l47, host)?;
                                        'blk_12: {
                                            if s_i32_0 != 0 {
                                                break 'blk_11;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l13, l47, host)?;
                                        l13 = s_i32_0;
                                        l48 = 1114722i64;
                                        l49 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l50 = s_i32_2;
                                        ops::i64_store(vm, 0, l50, 0u32, l48)?;
                                        ops::i64_store(vm, 0, l50, 8u32, l49)?;
                                        l51 = 1114112i64;
                                        l52 = 0i64;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l53 = s_i32_4;
                                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l47, host)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, 1i32, l50, 0i32, l53, 1i32, s_i32_6, host)?;
                                        l54 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                                        l4 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
                                        'blk_13: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l55 = l4;
                                                l56 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l57 = s_i32_0;
                                                ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                                                ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                                                l58 = l57;
                                                s_i32_0 = ops::i32_load(vm, 0, l54, 12u32)?;
                                                l59 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l60 = s_i32_0;
                                                ops::i32_store(vm, 0, l60, 0u32, l55)?;
                                                ops::i32_store8(vm, 0, l60, 4u32, l56)?;
                                                ops::i32_store(vm, 0, l60, 8u32, l58)?;
                                                ops::i32_store(vm, 0, l60, 12u32, l59)?;
                                                l61 = l60;
                                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                return Ok(l61);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                                        l62 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                                        l63 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                        l64 = s_i32_0;
                                        l65 = 0i32;
                                        'blk_14: {
                                            'blk_15: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l65, l64) != 0 {
                                                    break 'blk_14;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l63, ops::i32_mul(l65, 4i32)), 0u32)?;
                                                l66 = s_i32_0;
                                                'blk_16: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                    l67 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l67, host)?;
                                                    'blk_17: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l67, host)?;
                                                    l68 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                                    l4 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l69 = l4;
                                                            l70 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l71 = s_i32_0;
                                                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                            l72 = l71;
                                                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                                            l73 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l74 = s_i32_0;
                                                            ops::i32_store(vm, 0, l74, 0u32, l69)?;
                                                            ops::i32_store8(vm, 0, l74, 4u32, l70)?;
                                                            ops::i32_store(vm, 0, l74, 8u32, l72)?;
                                                            ops::i32_store(vm, 0, l74, 12u32, l73)?;
                                                            l75 = l74;
                                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                            return Ok(l75);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                                    l76 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                                                    'blk_20: {
                                                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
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
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l76, 0i64, l79, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
                                                    'blk_21: {
                                                        if ops::i32_ne(s_i32_0, 584i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l80 = 1114112i64;
                                                            l81 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l82 = s_i32_2;
                                                            ops::i64_store(vm, 0, l82, 0u32, l80)?;
                                                            ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l76, 2i64, l82, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_ne(s_i32_0, 595i32);
                                                        }
                                                    }
                                                    'blk_22: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l83 = 1114112i64;
                                                    l84 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l85 = s_i32_2;
                                                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                                                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l76, 1i64, l85, host)?;
                                                    l86 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l86, host)?;
                                                    l87 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l87, host)?;
                                                    'blk_23: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l14, l87, host)?;
                                                    l14 = s_i32_0;
                                                    l88 = 1114392i64;
                                                    l89 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l90 = s_i32_2;
                                                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l4, l87, l90, 1i32, host)?;
                                                    l91 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                                    l4 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                                                    'blk_24: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l92 = l4;
                                                            l93 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l94 = s_i32_0;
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
                                                    l99 = s_i32_0;
                                                    'blk_25: {
                                                        if ops::i32_eqz(l99) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l4, l86, host)?;
                                                            l100 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
                                                            l4 = s_i32_0;
                                                            vm.deduct_1(host)?;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 4u32)?;
                                                            'blk_26: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l101 = l4;
                                                                    l102 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l103 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                                                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                                                    l104 = l103;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l100, 8u32)?;
                                                                    l105 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l106 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l106, 0u32, l101)?;
                                                                    ops::i32_store8(vm, 0, l106, 4u32, l102)?;
                                                                    ops::i32_store(vm, 0, l106, 8u32, l104)?;
                                                                    ops::i32_store(vm, 0, l106, 12u32, l105)?;
                                                                    l107 = l106;
                                                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                                    return Ok(l107);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 5u32)?;
                                                            l99 = s_i32_0;
                                                        } else {
                                                        }
                                                    }
                                                    'blk_27: {
                                                        if l99 != 0 {
                                                            l108 = l86;
                                                            l109 = l87;
                                                            vm.deduct_1(host)?;
                                                            l110 = l21;
                                                            l111 = l27;
                                                            l112 = 0i32;
                                                            l113 = 0i32;
                                                            l114 = 0i32;
                                                            l115 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l116 = s_i32_1;
                                                            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                                                            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                                                            l117 = l116;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l118 = s_i32_1;
                                                            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                                            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                                            l119 = l118;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                                            l120 = s_i32_1;
                                                            ops::i32_store(vm, 0, l120, 0u32, l108)?;
                                                            ops::i32_store(vm, 0, l120, 4u32, l109)?;
                                                            ops::i32_store(vm, 0, l120, 8u32, l110)?;
                                                            ops::i32_store(vm, 0, l120, 12u32, l111)?;
                                                            ops::i32_store8(vm, 0, l120, 16u32, l112)?;
                                                            ops::i32_store8(vm, 0, l120, 17u32, l113)?;
                                                            ops::i32_store8(vm, 0, l120, 18u32, l114)?;
                                                            ops::i32_store8(vm, 0, l120, 19u32, l115)?;
                                                            ops::i32_store(vm, 0, l120, 20u32, l117)?;
                                                            ops::i32_store(vm, 0, l120, 24u32, l119)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l15, l120, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l65 = ops::i32_add(l65, 1i32);
                                                continue 'blk_15;
                                                break 'blk_15;
                                            }
                                        }
                                    }
                                    l46 = ops::i32_add(l46, 1i32);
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
    l121 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
    'blk_28: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l122 = l4;
            l123 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            l125 = l124;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            l127 = l126;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l128 = s_i32_0;
            ops::i32_store(vm, 0, l128, 0u32, l122)?;
            ops::i32_store8(vm, 0, l128, 4u32, l123)?;
            ops::i32_store(vm, 0, l128, 8u32, l125)?;
            ops::i32_store(vm, 0, l128, 12u32, l127)?;
            l129 = l128;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l129);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
    'blk_29: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l130 = s_i32_0;
            l131 = l121;
            s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
            l132 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l131, 4u32)?;
            l133 = s_i32_0;
            l134 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l134, l133) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l132, ops::i32_mul(l134, 4i32)), 0u32)?;
                    l135 = s_i32_0;
                    'blk_32: {
                        s_i32_1 = ops::i32_load(vm, 0, l135, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l4, s_i32_1, host)?;
                        l136 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
                        'blk_33: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l137 = l4;
                                l138 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l139 = s_i32_0;
                                ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                l140 = l139;
                                s_i32_0 = ops::i32_load(vm, 0, l136, 8u32)?;
                                l141 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l142 = s_i32_0;
                                ops::i32_store(vm, 0, l142, 0u32, l137)?;
                                ops::i32_store8(vm, 0, l142, 4u32, l138)?;
                                ops::i32_store(vm, 0, l142, 8u32, l140)?;
                                ops::i32_store(vm, 0, l142, 12u32, l141)?;
                                l143 = l142;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l143);
                            } else {
                            }
                        }
                        l144 = l135;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l136, 5u32)?;
                        l145 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                        l146 = s_i32_1;
                        vm.memory_copy(0, 0, l146, l144, 28i32, host)?;
                        ops::i32_store8(vm, 0, l146, 16u32, l145)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l130, l146, host)?;
                    }
                    l134 = ops::i32_add(l134, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l130, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l121 = s_i32_0;
        } else {
        }
    }
    l147 = l121;
    s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
    l148 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
    l149 = s_i32_0;
    l150 = 0i32;
    'blk_34: {
        'blk_35: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l150, l149) != 0 {
                break 'blk_34;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l148, ops::i32_mul(l150, 4i32)), 0u32)?;
            l151 = s_i32_0;
            'blk_36: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l4, l151, host)?;
                l152 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l152, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                'blk_37: {
                    if s_i32_0 != 0 {
                        l153 = l4;
                        l154 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l155 = s_i32_0;
                        ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                        ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                        l156 = l155;
                        s_i32_0 = ops::i32_load(vm, 0, l152, 12u32)?;
                        l157 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l158 = s_i32_0;
                        ops::i32_store(vm, 0, l158, 0u32, l153)?;
                        ops::i32_store8(vm, 0, l158, 4u32, l154)?;
                        ops::i32_store(vm, 0, l158, 8u32, l156)?;
                        ops::i32_store(vm, 0, l158, 12u32, l157)?;
                        l159 = l158;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l159);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l152, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_38: {
                    if s_i32_0 != 0 {
                        l160 = l4;
                        l161 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l152, 8u32)?;
                        l162 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                        l163 = s_i32_0;
                        ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                        ops::i32_store(vm, 0, l163, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l163, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l163, 16u32, l162)?;
                        l164 = l163;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l165 = s_i32_0;
                        ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                        ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                        l166 = l165;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l167 = s_i32_0;
                        ops::i32_store(vm, 0, l167, 0u32, l160)?;
                        ops::i32_store8(vm, 0, l167, 4u32, l161)?;
                        ops::i32_store(vm, 0, l167, 8u32, l164)?;
                        ops::i32_store(vm, 0, l167, 12u32, l166)?;
                        l168 = l167;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l168);
                    } else {
                    }
                }
            }
            l150 = ops::i32_add(l150, 1i32);
            continue 'blk_35;
            break 'blk_35;
        }
    }
    l169 = l4;
    l170 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l171 = s_i32_0;
    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
    l172 = l171;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l173 = s_i32_0;
    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
    l174 = l173;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l175 = s_i32_0;
    ops::i32_store(vm, 0, l175, 0u32, l169)?;
    ops::i32_store8(vm, 0, l175, 4u32, l170)?;
    ops::i32_store(vm, 0, l175, 8u32, l172)?;
    ops::i32_store(vm, 0, l175, 12u32, l174)?;
    l176 = l175;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l176);
    }

    #[inline(never)]
    pub fn f_371d10b07c3c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    l7 = l4;
    l8 = 0i32;
    l9 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l10 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l12 = l13;
    l14 = l3;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l18, 17u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                'blk_6: {
                                    if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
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
                'blk_7: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l18, 19u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l18, 20u32)?;
                        l10 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l18, 24u32)?;
                        l12 = s_i32_0;
                        break 'blk_1;
                    } else {
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_8: {
        if ops::i32_eqz(l8) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            'blk_9: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l20 = l6;
                            l21 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
                            l22 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store(vm, 0, l23, 0u32, l20)?;
                            ops::i32_store8(vm, 0, l23, 4u32, l21)?;
                            ops::i32_store(vm, 0, l23, 8u32, l22)?;
                            l24 = l23;
                            l25 = l7;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store(vm, 0, l26, 0u32, l24)?;
                            ops::i32_store(vm, 0, l26, 4u32, l25)?;
                            l27 = l26;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(l27);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                    l7 = s_i32_0;
                } else {
                }
            }
            l28 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l30 = s_i32_0;
            l31 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l31, l30) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                    l32 = s_i32_0;
                    'blk_13: {
                        s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_14: {
                            if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_15: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l32, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, s_i32_1, host)?;
                                l33 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                                l6 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
                                'blk_16: {
                                    if s_i32_0 != 0 {
                                        l34 = l6;
                                        l35 = 0i32;
                                        s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                        l36 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                        l37 = s_i32_0;
                                        ops::i32_store(vm, 0, l37, 0u32, l34)?;
                                        ops::i32_store8(vm, 0, l37, 4u32, l35)?;
                                        ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                        l38 = l37;
                                        l39 = l7;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                        l40 = s_i32_0;
                                        ops::i32_store(vm, 0, l40, 0u32, l38)?;
                                        ops::i32_store(vm, 0, l40, 4u32, l39)?;
                                        l41 = l40;
                                        vm.set_mapped_i32(g_map, 0usize, l5)?;
                                        return Ok(l41);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
                                'blk_17: {
                                    if s_i32_0 != 0 {
                                        l8 = 1i32;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l33, 5u32)?;
                                        l9 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                        l10 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l33, 12u32)?;
                                        l12 = s_i32_0;
                                        break 'blk_11;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l31 = ops::i32_add(l31, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
        }
    }
    'blk_18: {
        if ops::i32_eqz(l8) != 0 {
            l42 = l6;
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l44, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l44, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l44, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l44, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l44, 42u32, 111i32)?;
            ops::i32_store8(vm, 0, l44, 43u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7359007571194307958i64)?;
            ops::i32_store8(vm, 0, l45, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l45, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l45, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l45, 27u32, 100i32)?;
            ops::i32_store8(vm, 0, l45, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l44, l45, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l46 = s_i32_1;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l46, 16u32, 7310595060052029033i64)?;
            ops::i64_store(vm, 0, l46, 24u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l46, 32u32, 8390039475830484595i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l46, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l42)?;
            ops::i32_store8(vm, 0, l48, 4u32, l43)?;
            ops::i32_store(vm, 0, l48, 8u32, l47)?;
            vm.deduct_1(host)?;
            l49 = l48;
            l50 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l49)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l6, l53, 0i32, host)?;
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l55 = l54;
            l56 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i32_store(vm, 0, l57, 4u32, l56)?;
            l58 = l57;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l58);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l54, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, s_i32_1, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l60 = l59;
            l61 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l60)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            l63 = l62;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l63);
        } else {
        }
    }
    'blk_21: {
        if l9 != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l59, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l6, l12, s_i32_2, host)?;
        } else {
            s_i32_2 = ops::i32_load(vm, 0, l59, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l6, l10, s_i32_2, host)?;
        }
    }
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
    'blk_22: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l65 = l6;
            l66 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l65)?;
            ops::i32_store8(vm, 0, l68, 4u32, l66)?;
            ops::i32_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            l70 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l69)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l72);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l64, 8u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l6, s_i32_1, l2, host)?;
    l73 = s_i32_0;
    l74 = l73;
    l75 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l74)?;
    ops::i32_store(vm, 0, l76, 4u32, l75)?;
    l77 = l76;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_f3cf2401be07(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                l18 = ops::i32_eq(s_i32_0, 1927i32);
                l19 = ops::i32_eq(l17, 2192i32);
                s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l20 = ops::i32_eq(s_i32_0, 2221i32);
                'blk_4: {
                    if ops::i32_eq(l17, 2221i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l17, 2192i32);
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
    pub fn f_bb76e36939f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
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
    let mut l34: i64 = 0i64;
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
    l6 = 1116333i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = 1116304i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l4, l10, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l4;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l25 = l4;
                            l26 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                            l27 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l28 = s_i32_0;
                            ops::i32_store(vm, 0, l28, 0u32, l25)?;
                            ops::i32_store8(vm, 0, l28, 4u32, l26)?;
                            ops::i32_store(vm, 0, l28, 8u32, l27)?;
                            l29 = l28;
                            l30 = l5;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, l29)?;
                            ops::i32_store(vm, 0, l31, 4u32, l30)?;
                            l32 = l31;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l32);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                    l5 = s_i32_0;
                } else {
                }
            }
            l33 = 1116333i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l37 = s_i32_2;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 16u32, l36)?;
            l38 = 1116304i64;
            l39 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_3;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, l37, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = l4;
                    l43 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l45, 4u32, l43)?;
                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    l47 = l5;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l46)?;
                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                    l49 = l48;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l49);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l23 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l50 = l4;
            l51 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 27i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l52, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l52, 24u32, 5937265352018960485i64)?;
            ops::i64_store(vm, 0, l52, 32u32, 7449363159240897581i64)?;
            ops::i32_store8(vm, 0, l52, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l52, 41u32, 76i32)?;
            ops::i32_store8(vm, 0, l52, 42u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l53, 16u32, 7310593875233369955i64)?;
            ops::i64_store(vm, 0, l53, 24u32, 8320773185300144242i64)?;
            ops::i64_store(vm, 0, l53, 32u32, 8097879392240100724i64)?;
            ops::i64_store(vm, 0, l53, 40u32, 7526482966033408104i64)?;
            ops::i32_store8(vm, 0, l53, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l53, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l52, l53, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l50)?;
            ops::i32_store8(vm, 0, l55, 4u32, l51)?;
            ops::i32_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            l57 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l56)?;
            ops::i32_store(vm, 0, l58, 4u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l4, l1, l23, l5, host)?;
    l60 = s_i32_0;
    l61 = l60;
    l62 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l63 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l63, 0u32, l61)?;
    ops::i32_store(vm, 0, l63, 4u32, l62)?;
    l64 = l63;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_8368e3db23f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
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
    let mut l34: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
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
    l6 = 1116304i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = 1116039i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l4, l10, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l4;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l25 = l4;
                            l26 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                            l27 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l28 = s_i32_0;
                            ops::i32_store(vm, 0, l28, 0u32, l25)?;
                            ops::i32_store8(vm, 0, l28, 4u32, l26)?;
                            ops::i32_store(vm, 0, l28, 8u32, l27)?;
                            l29 = l28;
                            l30 = l5;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, l29)?;
                            ops::i32_store(vm, 0, l31, 4u32, l30)?;
                            l32 = l31;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l32);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                    l5 = s_i32_0;
                } else {
                }
            }
            l33 = 1116304i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l37 = s_i32_2;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 16u32, l36)?;
            l38 = 1116039i64;
            l39 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_3;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, l37, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = l4;
                    l43 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l45, 4u32, l43)?;
                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    l47 = l5;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l46)?;
                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                    l49 = l48;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l49);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l23 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l50 = l4;
            l51 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 25i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l52, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l52, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l52, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l52, 40u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l53, 16u32, 7310593875233369955i64)?;
            ops::i64_store(vm, 0, l53, 24u32, 8320773185300144242i64)?;
            ops::i64_store(vm, 0, l53, 32u32, 8097879392240100724i64)?;
            ops::i64_store(vm, 0, l53, 40u32, 7526482966033408104i64)?;
            ops::i32_store8(vm, 0, l53, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l53, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l52, l53, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l50)?;
            ops::i32_store8(vm, 0, l55, 4u32, l51)?;
            ops::i32_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            l57 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l56)?;
            ops::i32_store(vm, 0, l58, 4u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l4, l1, l23, l5, host)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l61 = l60;
            vm.deduct_1(host)?;
            l62 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l61)?;
            ops::i32_store(vm, 0, l63, 4u32, l62)?;
            l64 = l63;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
    vm.deduct_1(host)?;
    l65 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
    l66 = ops::i64_extend_i32_u(s_i32_0);
    'blk_8: {
        if ops::i64_ge_u(l66, 2i64) != 0 {
            l67 = 1114112i64;
            l68 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l69 = s_i32_2;
            ops::i64_store(vm, 0, l69, 0u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l65, 0i64, l69, host)?;
            l70 = 1116039i64;
            l71 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_1;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l72, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l73 = 1114112i64;
                    l74 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_2;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l65, ops::i64_sub(l66, 1i64), l75, host)?;
                    l76 = 1116040i64;
                    l77 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l78 = s_i32_1;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l78, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l65, host)?;
        }
    }
    l79 = s_i32_0;
    'blk_11: {
        if ops::i32_eqz(l79) != 0 {
            l80 = l4;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 2338616625292667236i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 45i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l83, 32u32, 8030604369593581911i64)?;
            ops::i32_store8(vm, 0, l83, 40u32, 103i32)?;
            ops::i32_store8(vm, 0, l83, 41u32, 114i32)?;
            ops::i32_store8(vm, 0, l83, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l83, 43u32, 109i32)?;
            ops::i32_store8(vm, 0, l83, 44u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l82, l83, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
            l84 = s_i32_1;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 3977304304081126440i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 3618977790743031342i64)?;
            ops::i32_store8(vm, 0, l84, 32u32, 56i32)?;
            ops::i32_store8(vm, 0, l84, 33u32, 41i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l84, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            l88 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, l87)?;
            ops::i32_store(vm, 0, l89, 4u32, l88)?;
            l90 = l89;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l90);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l4, l65, host)?;
    l91 = s_i32_0;
    l92 = l91;
    l93 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l92)?;
    ops::i32_store(vm, 0, l94, 4u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_74359a6f2c85(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_2: {
        if ops::i32_ge_u(l2, 2192i32) != 0 {
            s_i32_0 = ops::i32_le_u(l2, 2242i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            'blk_4: {
                if ops::i32_ne(l2, 2215i32) != 0 {
                    s_i32_0 = ops::i32_ne(l2, 2239i32);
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
    'blk_5: {
        if ops::i32_ge_u(l2, 2448i32) != 0 {
            s_i32_0 = ops::i32_le_u(l2, 2585i32);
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
    'blk_7: {
        if ops::i32_ge_u(l2, 2609i32) != 0 {
            s_i32_0 = ops::i32_le_u(l2, 2679i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_8089e4296f27_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 1i32;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store8(vm, 0, l9, 4u32, l5)?;
            ops::i32_store8(vm, 0, l9, 5u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l0;
            l12 = 1i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store8(vm, 0, l16, 5u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l18 = l0;
            l19 = 1i32;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l18)?;
            ops::i32_store8(vm, 0, l23, 4u32, l19)?;
            ops::i32_store8(vm, 0, l23, 5u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    l25 = l0;
    l26 = l1;
    l27 = l2;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    let __t0 = l25;
    let __t1 = l26;
    let __t2 = l27;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_8089e4296f27(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8089e4296f27_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f1839448b75b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
            l3 = ops::i64_sub(l3, 1i64);
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    l10 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    l12 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l10)?;
                    ops::i32_store(vm, 0, l15, 8u32, l12)?;
                    ops::i32_store(vm, 0, l15, 12u32, l14)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l9)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                }
            }
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l20 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                            ops::i32_store(vm, 0, l22, 4u32, l21)?;
                            l23 = l22;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l23);
                        } else {
                        }
                    }
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    l28 = l27;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_110cd55eaa7a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                'blk_4: {
                    if ops::i64_le_u(s_i64_0, l1) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l8, host)?;
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_ce2b16679f95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_2: {
        if ops::i32_eq(l20, 517i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l20, 518i32);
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
    'blk_4: {
        if ops::i32_eq(l20, 203i32) != 0 {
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
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 204i32) != 0 {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l59 = s_i32_0;
            vm.deduct_1(host)?;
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
    'blk_8: {
        if ops::i32_eq(l20, 260i32) != 0 {
            l61 = 260i32;
            l62 = 261i32;
        } else {
            'blk_9: {
                if ops::i32_eq(l20, 6i32) != 0 {
                    l61 = 6i32;
                    l62 = 7i32;
                } else {
                    'blk_10: {
                        if ops::i32_eq(l20, 310i32) != 0 {
                            l61 = 310i32;
                            l62 = 311i32;
                        } else {
                            'blk_11: {
                                if ops::i32_eq(l20, 559i32) != 0 {
                                    l61 = 559i32;
                                    l62 = 560i32;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l20, 2215i32) != 0 {
                                            l61 = 2215i32;
                                            l62 = 2216i32;
                                        } else {
                                            'blk_13: {
                                                if ops::i32_eq(l20, 511i32) != 0 {
                                                    l61 = 511i32;
                                                    l62 = 512i32;
                                                } else {
                                                    'blk_14: {
                                                        if ops::i32_eq(l20, 390i32) != 0 {
                                                            l61 = 390i32;
                                                            l62 = 391i32;
                                                        } else {
                                                            'blk_15: {
                                                                if ops::i32_eq(l20, 393i32) != 0 {
                                                                    l61 = 393i32;
                                                                    l62 = 394i32;
                                                                } else {
                                                                    'blk_16: {
                                                                        if ops::i32_eq(l20, 395i32) != 0 {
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
                                                                            ops::i32_store(vm, 0, l69, 0u32, l67)?;
                                                                            ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                                                            l70 = l69;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l71 = s_i32_0;
                                                                            vm.deduct_1(host)?;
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
            'blk_20: {
                if ops::i32_eq(l80, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l80, 2239i32);
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l81 = ops::i64_add(l76, 1i64);
                    'blk_22: {
                        if ops::i32_eq(l80, 2239i32) != 0 {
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
                                    s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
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
                    'blk_26: {
                        if ops::i32_eq(l80, 260i32) != 0 {
                            'blk_27: {
                                if ops::i32_eq(l61, 260i32) != 0 {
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
                                    'blk_30: {
                                        if ops::i32_eq(l115, 255i32) != 0 {
                                            l110 = ops::i64_add(l110, 2i64);
                                        } else {
                                            'blk_31: {
                                                if ops::i32_eq(l115, 261i32) != 0 {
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
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    vm.deduct_1(host)?;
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
            ops::i64_store(vm, 0, l132, 0u32, l130)?;
            ops::i64_store(vm, 0, l132, 8u32, l131)?;
            l133 = l132;
            l134 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            vm.deduct_1(host)?;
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
    ops::i64_store(vm, 0, l144, 0u32, l142)?;
    ops::i64_store(vm, 0, l144, 8u32, l143)?;
    l145 = l144;
    l146 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    vm.deduct_1(host)?;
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
    pub fn f_58b55a9eca4a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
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
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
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
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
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
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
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
    l19 = 1114370i64;
    l20 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_2;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l23 = l5;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            l27 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l23)?;
            ops::i32_store8(vm, 0, l29, 4u32, l24)?;
            ops::i32_store(vm, 0, l29, 8u32, l26)?;
            ops::i64_store(vm, 0, l29, 16u32, l27)?;
            ops::i32_store(vm, 0, l29, 24u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l31 = l5;
            l32 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            l35 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l36, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l36, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l36, 32u32, 3611996045403299955i64)?;
            ops::i64_store(vm, 0, l36, 40u32, 3611996045634844725i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l37 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l37, 16u32, 7881706585693632821i64)?;
            ops::i32_store8(vm, 0, l37, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l37, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l37, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l37, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l37, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l36, l37, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l38 = s_i32_1;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l38, 16u32, 7308895112555032419i64)?;
            ops::i32_store8(vm, 0, l38, 24u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l38, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l31)?;
            ops::i32_store8(vm, 0, l40, 4u32, l32)?;
            ops::i32_store(vm, 0, l40, 8u32, l34)?;
            ops::i64_store(vm, 0, l40, 16u32, l35)?;
            ops::i32_store(vm, 0, l40, 24u32, l39)?;
            l41 = l40;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l41);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l5, l1, l6, l3, 1i32, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l43 = l42;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l43);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, 0i64, host)?;
    l44 = s_i32_0;
    l45 = l44;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l46 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l42, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l47 = l5;
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    l51 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 8746398594471190892i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 7310021098310300192i64)?;
                    ops::i32_store8(vm, 0, l52, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l52, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l52, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l52, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 6566359772972345715i64)?;
                    ops::i32_store8(vm, 0, l53, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l53, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l53, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l53, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l53, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l52, l53, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 7887324063362735463i64)?;
                    ops::i32_store8(vm, 0, l54, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l54, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l54, 26u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l54, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l47)?;
                    ops::i32_store8(vm, 0, l56, 4u32, l48)?;
                    ops::i32_store(vm, 0, l56, 8u32, l50)?;
                    ops::i64_store(vm, 0, l56, 16u32, l51)?;
                    ops::i32_store(vm, 0, l56, 24u32, l55)?;
                    l57 = l56;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l57);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
            l58 = s_i32_0;
            l59 = l5;
            l60 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            l63 = l2;
            l64 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, l59)?;
            ops::i32_store8(vm, 0, l65, 4u32, l60)?;
            ops::i32_store(vm, 0, l65, 8u32, l62)?;
            ops::i64_store(vm, 0, l65, 16u32, l63)?;
            ops::i32_store(vm, 0, l65, 24u32, l64)?;
            l66 = l65;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l66);
        }
    }
    l67 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l42, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l6 = s_i64_0;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l68 = l5;
            l69 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            l71 = l70;
            l72 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l73, 24u32, 3330470413848495136i64)?;
            ops::i64_store(vm, 0, l73, 32u32, 2321945572294214702i64)?;
            ops::i64_store(vm, 0, l73, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l73, 48u32, 114i32)?;
            ops::i32_store8(vm, 0, l73, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l73, 50u32, 105i32)?;
            ops::i32_store8(vm, 0, l73, 51u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l74, 16u32, 7022007265769122848i64)?;
            ops::i32_store8(vm, 0, l74, 24u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, l68)?;
            ops::i32_store8(vm, 0, l76, 4u32, l69)?;
            ops::i32_store(vm, 0, l76, 8u32, l71)?;
            ops::i64_store(vm, 0, l76, 16u32, l72)?;
            ops::i32_store(vm, 0, l76, 24u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l77);
        } else {
        }
    }
    l78 = 1114112i64;
    l79 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l80 = s_i32_3;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, l80, host)?;
    l81 = 1114371i64;
    l82 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l83 = s_i32_2;
    ops::i64_store(vm, 0, l83, 0u32, l81)?;
    ops::i64_store(vm, 0, l83, 8u32, l82)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, l83, host)?;
    l84 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l85 = l5;
            l86 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l88 = l87;
            l89 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l85)?;
            ops::i32_store8(vm, 0, l91, 4u32, l86)?;
            ops::i32_store(vm, 0, l91, 8u32, l88)?;
            ops::i64_store(vm, 0, l91, 16u32, l89)?;
            ops::i32_store(vm, 0, l91, 24u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l92);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 5u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l93 = l5;
            l94 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            l96 = l95;
            l97 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 32i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l98, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l98, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l98, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l98, 32u32, 7814980523677524083i64)?;
            ops::i64_store(vm, 0, l98, 40u32, 8312273157258944633i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 6998696519749169780i64)?;
            ops::i32_store8(vm, 0, l99, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l99, 25u32, 103i32)?;
            ops::i32_store8(vm, 0, l99, 26u32, 117i32)?;
            ops::i32_store8(vm, 0, l99, 27u32, 109i32)?;
            ops::i32_store8(vm, 0, l99, 28u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l98, l99, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l100 = s_i32_1;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l100, 16u32, 8245922028362691694i64)?;
            ops::i64_store(vm, 0, l100, 24u32, 4122256148613308517i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l100, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l101 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l93)?;
            ops::i32_store8(vm, 0, l102, 4u32, l94)?;
            ops::i32_store(vm, 0, l102, 8u32, l96)?;
            ops::i64_store(vm, 0, l102, 16u32, l97)?;
            ops::i32_store(vm, 0, l102, 24u32, l101)?;
            l103 = l102;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l103);
        } else {
        }
    }
    l104 = ops::i64_add(l6, 1i64);
    l105 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
            l106 = 1114112i64;
            l107 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l108 = s_i32_2;
            ops::i64_store(vm, 0, l108, 0u32, l106)?;
            ops::i64_store(vm, 0, l108, 8u32, l107)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l67, ops::i64_sub(ops::i64_extend_i32_u(s_i32_1), 1i64), l108, host)?;
            l109 = s_i32_0;
            vm.deduct_1(host)?;
            l110 = 10i64;
            l111 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l112 = s_i32_2;
            ops::i64_store(vm, 0, l112, 0u32, l110)?;
            ops::i64_store(vm, 0, l112, 8u32, l111)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, l109, l112, host)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l113, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l114 = l5;
                    l115 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                    l117 = l116;
                    l118 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
                    l119 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, l114)?;
                    ops::i32_store8(vm, 0, l120, 4u32, l115)?;
                    ops::i32_store(vm, 0, l120, 8u32, l117)?;
                    ops::i64_store(vm, 0, l120, 16u32, l118)?;
                    ops::i32_store(vm, 0, l120, 24u32, l119)?;
                    l121 = l120;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l121);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l113, 5u32)?;
            l105 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l122 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l122, l67, host)?;
    'blk_12: {
        if ops::i32_eqz(l105) != 0 {
            l123 = 10i64;
            l124 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l125 = s_i32_1;
            ops::i64_store(vm, 0, l125, 0u32, l123)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l125, 8u32, l124)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l122, l125, host)?;
        } else {
        }
    }
    l126 = l5;
    l127 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l122, host)?;
    l128 = s_i32_0;
    l129 = l104;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, l126)?;
    ops::i32_store8(vm, 0, l132, 4u32, l127)?;
    ops::i32_store(vm, 0, l132, 8u32, l128)?;
    ops::i64_store(vm, 0, l132, 16u32, l129)?;
    ops::i32_store(vm, 0, l132, 24u32, l131)?;
    l133 = l132;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l133);
    }

    #[inline(never)]
    pub fn f_a8933217d2a0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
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
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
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
    l61 = 1114652i64;
    l62 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l63 = s_i32_2;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l63, host)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.deduct_1(host)?;
            l65 = l6;
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            l69 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l65)?;
            ops::i32_store8(vm, 0, l71, 4u32, l66)?;
            ops::i32_store(vm, 0, l71, 8u32, l68)?;
            ops::i64_store(vm, 0, l71, 16u32, l69)?;
            ops::i32_store(vm, 0, l71, 24u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 5u32)?;
    l73 = s_i32_0;
    l74 = 0i32;
    'blk_8: {
        if ops::i32_eqz(l73) != 0 {
            l75 = 1114388i64;
            l76 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_2;
            ops::i64_store(vm, 0, l77, 0u32, l75)?;
            ops::i64_store(vm, 0, l77, 8u32, l76)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l77, host)?;
            l78 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l79 = l6;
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
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l78, 5u32)?;
            l73 = s_i32_0;
            l74 = 1i32;
        } else {
        }
    }
    'blk_10: {
        if l73 != 0 {
            l87 = l6;
            l88 = l1;
            l89 = l2;
            l90 = l7;
            l91 = l74;
            l92 = l3;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t0 = l87;
            let __t1 = l88;
            let __t2 = l89;
            let __t3 = l90;
            let __t4 = l91;
            let __t5 = l92;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3, __t4, __t5);
        } else {
        }
    }
    l93 = 1114509i64;
    l94 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l95 = s_i32_2;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l95, host)?;
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l97 = l6;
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
            ops::i64_store(vm, 0, l103, 16u32, l101)?;
            ops::i32_store(vm, 0, l103, 24u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l104));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 5u32)?;
    l105 = s_i32_0;
    'blk_12: {
        if ops::i32_eqz(l105) != 0 {
            l106 = 1114673i64;
            l107 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l108 = s_i32_2;
            ops::i64_store(vm, 0, l108, 0u32, l106)?;
            ops::i64_store(vm, 0, l108, 8u32, l107)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l108, host)?;
            l109 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l109, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l110 = l6;
                    l111 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                    l113 = l112;
                    l114 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l109, 8u32)?;
                    l115 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, l110)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l116, 4u32, l111)?;
                    ops::i32_store(vm, 0, l116, 8u32, l113)?;
                    ops::i64_store(vm, 0, l116, 16u32, l114)?;
                    ops::i32_store(vm, 0, l116, 24u32, l115)?;
                    l117 = l116;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l117));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l109, 5u32)?;
            l105 = s_i32_0;
        } else {
        }
    }
    'blk_14: {
        if l105 != 0 {
            l118 = l6;
            l119 = l1;
            l120 = l2;
            l121 = l7;
            l122 = l3;
            l123 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t6 = l118;
            let __t7 = l119;
            let __t8 = l120;
            let __t9 = l121;
            let __t10 = l122;
            let __t11 = l123;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 9usize, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    l124 = 1114368i64;
    l125 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l126 = s_i32_2;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l126, 0u32, l124)?;
    ops::i64_store(vm, 0, l126, 8u32, l125)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l126, host)?;
    l127 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l128 = l6;
            l129 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            l132 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
            l133 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, l128)?;
            ops::i32_store8(vm, 0, l134, 4u32, l129)?;
            ops::i32_store(vm, 0, l134, 8u32, l131)?;
            ops::i64_store(vm, 0, l134, 16u32, l132)?;
            ops::i32_store(vm, 0, l134, 24u32, l133)?;
            l135 = l134;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l135));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l127, 5u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 10usize, l6, l1, l7, l3, host)?;
            l136 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l137 = l136;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
                } else {
                }
            }
            l138 = l6;
            l139 = 1i32;
            l140 = 1114376i64;
            l141 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i64_store(vm, 0, l142, 0u32, l140)?;
            ops::i64_store(vm, 0, l142, 8u32, l141)?;
            s_i32_1 = ops::i32_load(vm, 0, l136, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l142, s_i32_1, host)?;
            l143 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l136, 16u32)?;
            l144 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
            l146 = l145;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l147 = s_i32_0;
            ops::i32_store(vm, 0, l147, 0u32, l138)?;
            ops::i32_store8(vm, 0, l147, 4u32, l139)?;
            ops::i32_store(vm, 0, l147, 8u32, l143)?;
            ops::i64_store(vm, 0, l147, 16u32, l144)?;
            ops::i32_store(vm, 0, l147, 24u32, l146)?;
            l148 = l147;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l148));
        } else {
        }
    }
    l149 = l6;
    l150 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l151 = s_i32_0;
    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
    l152 = l151;
    l153 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l154 = s_i32_0;
    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
    ops::i32_store(vm, 0, l154, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l154, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l154, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l154, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l154, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l154, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l154, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l154, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l154, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l154, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l154, host)?;
    l155 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l156 = s_i32_0;
    ops::i32_store(vm, 0, l156, 0u32, l149)?;
    ops::i32_store8(vm, 0, l156, 4u32, l150)?;
    ops::i32_store(vm, 0, l156, 8u32, l152)?;
    ops::i64_store(vm, 0, l156, 16u32, l153)?;
    ops::i32_store(vm, 0, l156, 24u32, l155)?;
    l157 = l156;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l157));
    }

    #[inline(never)]
    pub fn f_a8933217d2a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a8933217d2a0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ec47cee85095_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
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
    let mut l102: i64 = 0i64;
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
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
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
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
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
            'blk_8: {
                if ops::i32_eq(l30, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l30, 2239i32);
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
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
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            vm.deduct_1(host)?;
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
            l38 = 1114347i64;
            l39 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l40 = s_i32_2;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = l8;
                    l43 = l9;
                    l44 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l45 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t12 = l42;
                    let __t13 = l43;
                    let __t14 = l44;
                    let __t15 = l45;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t12, __t13, __t14, __t15);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 5u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l46 = 1114348i64;
                    l47 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_4;
                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ec47cee85095(vm, dispatch, g_map, c_map, l8, l1, ops::i64_add(l11, 1i64), 1i32, l48, ops::i64_add(l5, 1i64), l9, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = l49;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l49, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l49, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l51 = 1114653i64;
            l52 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l53 = s_i32_2;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l55 = l8;
                    l56 = l9;
                    l57 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                    l58 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t16 = l55;
                    let __t17 = l56;
                    let __t18 = l57;
                    let __t19 = l58;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 5u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l59 = 1114654i64;
                    l60 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l61 = s_i32_4;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ec47cee85095(vm, dispatch, g_map, c_map, l8, l1, ops::i64_add(l11, 1i64), 1i32, l61, ops::i64_add(l5, 1i64), l9, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l63 = l62;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l62, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l62, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l62, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_19: {
                if ops::i32_eq(l30, 270i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 18usize, l8, l1, l11, l13, l5, l9, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l65 = l64;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l64, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l64, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l66 = 1114380i64;
            l67 = 0i64;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_2;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, l68, host)?;
            l69 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l70 = l8;
                    l71 = l9;
                    l72 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                    l73 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t20 = l70;
                    let __t21 = l71;
                    let __t22 = l72;
                    let __t23 = l73;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t20, __t21, __t22, __t23);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l69, 5u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 19usize, l8, l1, l11, l13, l5, l9, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l75 = l74;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l75));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l74, 12u32)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l74, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l76 = 1114368i64;
            l77 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l78 = s_i32_2;
            ops::i64_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l8, l17, l78, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = l8;
                    l81 = l9;
                    l82 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                    l83 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t24 = l80;
                    let __t25 = l81;
                    let __t26 = l82;
                    let __t27 = l83;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t24, __t25, __t26, __t27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 5u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 20usize, l8, l1, l17, l11, l9, host)?;
                    l84 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l85 = l84;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l84, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l84, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l8, l17, host)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l87 = l8;
                    l88 = l9;
                    l89 = l11;
                    s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                    l90 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    let __t28 = l87;
                    let __t29 = l88;
                    let __t30 = l89;
                    let __t31 = l90;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t28, __t29, __t30, __t31);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 5u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 22usize, l8, l1, l11, l9, 0i32, host)?;
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l92 = l8;
                            l93 = l9;
                            l94 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l91, 24u32)?;
                            l95 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            let __t32 = l92;
                            let __t33 = l93;
                            let __t34 = l94;
                            let __t35 = l95;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t32, __t33, __t34, __t35);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, s_i32_0, 0i64, host)?;
                    l96 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
                    'blk_30: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                            l97 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l91, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_31: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l97, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l91, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                            l98 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l91, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l91, 16u32)?;
                    l11 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l30, 260i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_33: {
                        if ops::i32_eq(l30, 6i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l30, 203i32);
                        }
                    }
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l1, l11, host)?;
                    l99 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
                    'blk_35: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
                            l100 = s_i32_0;
                            l101 = l1;
                            l102 = l11;
                            s_i64_0 = ops::i64_load(vm, 0, l100, 8u32)?;
                            vm.deduct_1(host)?;
                            l103 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l102, l103) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l101, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l103, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l104 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 25usize, l101, l102, l103, host)?;
                                    l105 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store8(vm, 0, l106, 0u32, l104)?;
                                    ops::i32_store(vm, 0, l106, 4u32, l105)?;
                                    s_i32_0 = l106;
                                } else {
                                    l107 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                    l109 = l108;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l110 = s_i32_0;
                                    ops::i32_store8(vm, 0, l110, 0u32, l107)?;
                                    ops::i32_store(vm, 0, l110, 4u32, l109)?;
                                    s_i32_0 = l110;
                                }
                            }
                            l111 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                                    l112 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, l112, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l100, 8u32)?;
                            l11 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
                            'blk_39: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                                    l113 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    l114 = l8;
                                    l115 = l9;
                                    l116 = l11;
                                    l117 = l113;
                                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                                    let __t36 = l114;
                                    let __t37 = l115;
                                    let __t38 = l116;
                                    let __t39 = l117;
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
            vm.deduct_1(host)?;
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
            l118 = l8;
            l119 = l9;
            l120 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l121, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l121, 24u32, 2320817473364116512i64)?;
            ops::i64_store(vm, 0, l121, 32u32, 3761948674454745711i64)?;
            ops::i64_store(vm, 0, l121, 40u32, 2334395605573640241i64)?;
            ops::i32_store8(vm, 0, l121, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l121, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l121, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l121, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l122 = s_i32_1;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l122, 16u32, 7955925892426787169i64)?;
            ops::i32_store8(vm, 0, l122, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l122, 25u32, 68i32)?;
            ops::i32_store8(vm, 0, l122, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l122, 27u32, 32i32)?;
            ops::i32_store8(vm, 0, l122, 28u32, 100i32)?;
            ops::i32_store8(vm, 0, l122, 29u32, 111i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l121, l122, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
            l123 = s_i32_1;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l123, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l123, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l123, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l123, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l123, 20u32, 110i32)?;
            ops::i32_store8(vm, 0, l123, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l123, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l124 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t40 = l118;
            let __t41 = l119;
            let __t42 = l120;
            let __t43 = l124;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t40, __t41, __t42, __t43);
        } else {
        }
    }
    l125 = l8;
    l126 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l10, host)?;
    l127 = s_i32_0;
    l128 = l9;
    l129 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, l125)?;
    ops::i32_store8(vm, 0, l132, 4u32, l126)?;
    ops::i32_store(vm, 0, l132, 8u32, l127)?;
    ops::i32_store(vm, 0, l132, 12u32, l128)?;
    ops::i64_store(vm, 0, l132, 16u32, l129)?;
    ops::i32_store(vm, 0, l132, 24u32, l131)?;
    l133 = l132;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l133));
    }

    #[inline(never)]
    pub fn f_ec47cee85095(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ec47cee85095_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e99717972070(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            'blk_3: {
                if ops::i32_eq(s_i32_0, 262i32) != 0 {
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
                                            'blk_9: {
                                                if ops::i32_eq(l18, 255i32) != 0 {
                                                    l7 = ops::i64_add(l7, 2i64);
                                                } else {
                                                    'blk_10: {
                                                        if ops::i32_eq(l18, 262i32) != 0 {
                                                            l14 = ops::i64_add(l14, 1i64);
                                                        } else {
                                                            'blk_11: {
                                                                if ops::i32_eq(l18, 263i32) != 0 {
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
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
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
    vm.deduct_1(host)?;
    l56 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_6f4f29c38326(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            s_i32_0 = ops::i32_ne(s_i32_0, 310i32);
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
            s_i32_0 = ops::i32_eq(s_i32_0, 6i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l46, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
                    l51 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l51, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l46 = s_i64_0;
                } else {
                    vm.deduct_1(host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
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
    l82 = 0i64;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l83 = s_i32_2;
    ops::i64_store(vm, 0, l83, 0u32, l81)?;
    ops::i64_store(vm, 0, l83, 8u32, l82)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l46, l83, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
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
                    'blk_14: {
                        if ops::i32_eq(l88, 255i32) != 0 {
                            l46 = ops::i64_add(l46, 2i64);
                        } else {
                            'blk_15: {
                                if ops::i32_eq(l88, 262i32) != 0 {
                                    l84 = ops::i64_add(l84, 1i64);
                                } else {
                                    'blk_16: {
                                        if ops::i32_eq(l88, 263i32) != 0 {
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
            'blk_20: {
                if ops::i32_eq(s_i32_0, 312i32) != 0 {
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
    pub fn f_8822639a86d5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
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
            l25 = 1114381i64;
            l26 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_2;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l7, s_i32_1, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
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
                    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l30)?;
                    ops::i32_store(vm, 0, l36, 8u32, l32)?;
                    ops::i32_store(vm, 0, l36, 12u32, l33)?;
                    ops::i64_store(vm, 0, l36, 16u32, l34)?;
                    ops::i32_store(vm, 0, l36, 24u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 5u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 6usize, l7, l1, ops::i64_add(l21, 1i64), l5, 0i32, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l39 = l7;
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            l43 = l5;
                            l44 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 24u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, l39)?;
                            ops::i32_store8(vm, 0, l46, 4u32, l40)?;
                            ops::i32_store(vm, 0, l46, 8u32, l42)?;
                            ops::i32_store(vm, 0, l46, 12u32, l43)?;
                            ops::i64_store(vm, 0, l46, 16u32, l44)?;
                            ops::i32_store(vm, 0, l46, 24u32, l45)?;
                            l47 = l46;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            vm.deduct_1(host)?;
                            return Ok(l47);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                    l48 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, l5, host)?;
                    l49 = l4;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                    l50 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l51 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_1;
                    ops::i64_store(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store(vm, 0, l52, 8u32, l50)?;
                    ops::i32_store(vm, 0, l52, 12u32, l51)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l48, l52, host)?;
                    l53 = l7;
                    l54 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l48, host)?;
                    l57 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l38, 16u32)?;
                    l58 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l53)?;
                    ops::i32_store8(vm, 0, l61, 4u32, l54)?;
                    ops::i32_store(vm, 0, l61, 8u32, l56)?;
                    ops::i32_store(vm, 0, l61, 12u32, l57)?;
                    ops::i64_store(vm, 0, l61, 16u32, l58)?;
                    ops::i32_store(vm, 0, l61, 24u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l62);
                } else {
                }
            }
        } else {
        }
    }
    l63 = l1;
    l64 = l2;
    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
    l65 = s_i64_0;
    'blk_6: {
        if ops::i64_le_u(l64, l65) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l63, 4u32)?;
            s_i32_0 = ops::i64_le_u(l65, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l66 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l63, l64, l65, host)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l68 = s_i32_0;
            ops::i32_store8(vm, 0, l68, 0u32, l66)?;
            ops::i32_store(vm, 0, l68, 4u32, l67)?;
            s_i32_0 = l68;
        } else {
            l69 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l72 = s_i32_0;
            ops::i32_store8(vm, 0, l72, 0u32, l69)?;
            ops::i32_store(vm, 0, l72, 4u32, l71)?;
            s_i32_0 = l72;
        }
    }
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l74 = s_i32_0;
            s_i32_0 = l74;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            s_i32_0 = l75;
        }
    }
    l76 = s_i32_0;
    vm.deduct_1(host)?;
    l77 = l7;
    l78 = 1i32;
    l79 = l76;
    l80 = l5;
    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
    l81 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    l83 = l82;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, l77)?;
    ops::i32_store8(vm, 0, l84, 4u32, l78)?;
    ops::i32_store(vm, 0, l84, 8u32, l79)?;
    ops::i32_store(vm, 0, l84, 12u32, l80)?;
    ops::i64_store(vm, 0, l84, 16u32, l81)?;
    ops::i32_store(vm, 0, l84, 24u32, l83)?;
    l85 = l84;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l85);
    }

}
