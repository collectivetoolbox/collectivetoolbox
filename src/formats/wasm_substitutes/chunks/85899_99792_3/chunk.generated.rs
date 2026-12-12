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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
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

    #[inline(never)]
    pub fn f_7b5065e5ca9e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 2i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store8(vm, 0, l11, 5u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l13 = l3;
            l14 = 0i32;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l13)?;
            ops::i32_store8(vm, 0, l20, 4u32, l14)?;
            ops::i32_store8(vm, 0, l20, 5u32, l15)?;
            ops::i32_store(vm, 0, l20, 8u32, l17)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l22, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l23 = l3;
            l24 = 1i32;
            l25 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            l28 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l23)?;
            ops::i32_store8(vm, 0, l29, 4u32, l24)?;
            ops::i32_store8(vm, 0, l29, 5u32, l25)?;
            ops::i32_store(vm, 0, l29, 8u32, l27)?;
            ops::i32_store(vm, 0, l29, 12u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l32 = l3;
            l33 = 2i32;
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l35, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l35, 32u32, 8079569213543292985i64)?;
            ops::i32_store8(vm, 0, l35, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l35, 41u32, 121i32)?;
            ops::i32_store8(vm, 0, l35, 42u32, 108i32)?;
            ops::i32_store8(vm, 0, l35, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l35, 44u32, 97i32)?;
            ops::i32_store8(vm, 0, l35, 45u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l35, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l37 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l32)?;
            ops::i32_store8(vm, 0, l39, 4u32, l33)?;
            ops::i32_store8(vm, 0, l39, 5u32, l34)?;
            ops::i32_store(vm, 0, l39, 8u32, l36)?;
            ops::i32_store(vm, 0, l39, 12u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l41 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l41, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l42 = l3;
            l43 = 1i32;
            l44 = 0i32;
            l45 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l42)?;
            ops::i32_store8(vm, 0, l48, 4u32, l43)?;
            ops::i32_store8(vm, 0, l48, 5u32, l44)?;
            ops::i32_store(vm, 0, l48, 8u32, l45)?;
            ops::i32_store(vm, 0, l48, 12u32, l47)?;
            l49 = l48;
            return Ok(l49);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l50 = l1;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l51 = s_i32_2;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 16u32, l50)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, l41, l51, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l53 = l3;
            l54 = 2i32;
            l55 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l53)?;
            ops::i32_store8(vm, 0, l59, 4u32, l54)?;
            ops::i32_store8(vm, 0, l59, 5u32, l55)?;
            ops::i32_store(vm, 0, l59, 8u32, l56)?;
            ops::i32_store(vm, 0, l59, 12u32, l58)?;
            l60 = l59;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l61 = l3;
            l62 = 0i32;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l61)?;
            ops::i32_store8(vm, 0, l68, 4u32, l62)?;
            ops::i32_store8(vm, 0, l68, 5u32, l63)?;
            ops::i32_store(vm, 0, l68, 8u32, l65)?;
            ops::i32_store(vm, 0, l68, 12u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l70, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l71 = l3;
            l72 = 0i32;
            l73 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l71)?;
            ops::i32_store8(vm, 0, l78, 4u32, l72)?;
            ops::i32_store8(vm, 0, l78, 5u32, l73)?;
            ops::i32_store(vm, 0, l78, 8u32, l75)?;
            ops::i32_store(vm, 0, l78, 12u32, l77)?;
            l79 = l78;
            return Ok(l79);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l70, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l70, host)?;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l80 = l3;
            l81 = 1i32;
            l82 = 0i32;
            l83 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l85 = l84;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store8(vm, 0, l86, 5u32, l82)?;
            ops::i32_store(vm, 0, l86, 8u32, l83)?;
            ops::i32_store(vm, 0, l86, 12u32, l85)?;
            l87 = l86;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l88 = 1114112i64;
            l89 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l90 = s_i32_2;
            ops::i64_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l70, 0i64, l90, host)?;
            l91 = 1114372i64;
            vm.deduct_1(host)?;
            l92 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l93 = s_i32_1;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l93, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l94 = 1114112i64;
            l95 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l96 = s_i32_2;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l70, 0i64, l96, host)?;
            vm.deduct_1(host)?;
            l97 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, l97, l2, host)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l99 = l98;
                    return Ok(l99);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l100 = l3;
                    l101 = 1i32;
                    l102 = 0i32;
                    l103 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    l105 = l104;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, l100)?;
                    ops::i32_store8(vm, 0, l106, 4u32, l101)?;
                    ops::i32_store8(vm, 0, l106, 5u32, l102)?;
                    ops::i32_store(vm, 0, l106, 8u32, l103)?;
                    ops::i32_store(vm, 0, l106, 12u32, l105)?;
                    l107 = l106;
                    return Ok(l107);
                } else {
                }
            }
        } else {
        }
    }
    l108 = l3;
    l109 = 0i32;
    l110 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    l112 = l111;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, l108)?;
    ops::i32_store8(vm, 0, l115, 4u32, l109)?;
    ops::i32_store8(vm, 0, l115, 5u32, l110)?;
    ops::i32_store(vm, 0, l115, 8u32, l112)?;
    ops::i32_store(vm, 0, l115, 12u32, l114)?;
    l116 = l115;
    return Ok(l116);
    }

    #[inline(never)]
    pub fn f_dcfb91efad95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 4708267568373264999i64)?;
            ops::i64_store(vm, 0, l8, 40u32, 8390891550143434067i64)?;
            ops::i32_store8(vm, 0, l8, 48u32, 104i32)?;
            ops::i32_store8(vm, 0, l8, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 51u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, l2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l3, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 9usize, l12, l16, l3, l4, l15, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l12;
            l19 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l18)?;
            ops::i32_store8(vm, 0, l21, 4u32, l19)?;
            ops::i32_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    l23 = l12;
    l24 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, l23)?;
    ops::i32_store8(vm, 0, l26, 4u32, l24)?;
    ops::i32_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_7676718a1ff2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 4708267568373264999i64)?;
            ops::i32_store8(vm, 0, l8, 40u32, 83i32)?;
            ops::i32_store8(vm, 0, l8, 41u32, 77i32)?;
            ops::i32_store8(vm, 0, l8, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l8, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 45u32, 100i32)?;
            ops::i32_store8(vm, 0, l8, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l2, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l12;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l19 = l12;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 4708267568373264967i64)?;
            ops::i64_store(vm, 0, l21, 24u32, 2334382411613228371i64)?;
            ops::i64_store(vm, 0, l21, 32u32, 7598543892943762281i64)?;
            ops::i64_store(vm, 0, l21, 40u32, 7955925892589447022i64)?;
            ops::i32_store8(vm, 0, l21, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l21, 49u32, 99i32)?;
            ops::i32_store8(vm, 0, l21, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l21, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l21, 52u32, 118i32)?;
            ops::i32_store8(vm, 0, l21, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l19)?;
            ops::i32_store8(vm, 0, l23, 4u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 0i64, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 586i32) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 1i64, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 615i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l27 = l28;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l2, host)?;
    l29 = s_i32_0;
    l30 = l5;
    'blk_6: {
        if l26 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l31 = l12;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l33, 4u32, 43i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 43i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l33, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l33, 32u32, 4708267568373264999i64)?;
                    ops::i64_store(vm, 0, l33, 40u32, 8388363798446099795i64)?;
                    ops::i64_store(vm, 0, l33, 48u32, 7526766700062253177i64)?;
                    ops::i32_store8(vm, 0, l33, 56u32, 97i32)?;
                    ops::i32_store8(vm, 0, l33, 57u32, 110i32)?;
                    ops::i32_store8(vm, 0, l33, 58u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l33, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l35, 4u32, l32)?;
                    ops::i32_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l12 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l38 = l12;
                    l39 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l41, 4u32, l39)?;
                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l43 = l12;
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 37i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l45, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l45, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l45, 32u32, 7598807740088020512i64)?;
                    ops::i64_store(vm, 0, l45, 40u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l45, 48u32, 100i32)?;
                    ops::i32_store8(vm, 0, l45, 49u32, 101i32)?;
                    ops::i32_store8(vm, 0, l45, 50u32, 99i32)?;
                    ops::i32_store8(vm, 0, l45, 51u32, 111i32)?;
                    ops::i32_store8(vm, 0, l45, 52u32, 109i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l46 = s_i32_1;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l46, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l45, l46, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l43)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l44)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
            l27 = s_i32_0;
        } else {
            l50 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l51 = s_i32_2;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 16u32, l50)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l25, l51, host)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l53 = l12;
                    l54 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l53)?;
                    ops::i32_store8(vm, 0, l56, 4u32, l54)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
            l27 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l27, l3, host)?;
    l58 = s_i32_0;
    let __t0 = l12;
    let __t1 = l58;
    let __t2 = l3;
    let __t3 = l29;
    let __t4 = l30;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_7676718a1ff2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7676718a1ff2_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ef3400598853(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l5)?;
            ops::i32_store8(vm, 0, l14, 4u32, l6)?;
            ops::i32_store(vm, 0, l14, 8u32, l8)?;
            ops::i32_store8(vm, 0, l14, 12u32, l9)?;
            ops::i32_store(vm, 0, l14, 16u32, l11)?;
            ops::i32_store(vm, 0, l14, 20u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l4;
            l19 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l20 = s_i32_0;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l18)?;
            ops::i32_store8(vm, 0, l26, 4u32, l19)?;
            ops::i32_store(vm, 0, l26, 8u32, l20)?;
            ops::i32_store8(vm, 0, l26, 12u32, l21)?;
            ops::i32_store(vm, 0, l26, 16u32, l23)?;
            ops::i32_store(vm, 0, l26, 20u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = l4;
            l29 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l28)?;
            ops::i32_store8(vm, 0, l36, 4u32, l29)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i32_store8(vm, 0, l36, 12u32, l32)?;
            ops::i32_store(vm, 0, l36, 16u32, l33)?;
            ops::i32_store(vm, 0, l36, 20u32, l35)?;
            l37 = l36;
            vm.deduct_1(host)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l4, l16, l2, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = l4;
            l40 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l41 = s_i32_0;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l39)?;
            ops::i32_store8(vm, 0, l47, 4u32, l40)?;
            ops::i32_store(vm, 0, l47, 8u32, l41)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l47, 12u32, l42)?;
            ops::i32_store(vm, 0, l47, 16u32, l44)?;
            ops::i32_store(vm, 0, l47, 20u32, l46)?;
            l48 = l47;
            return Ok(l48);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l49 = l4;
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            l53 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l49)?;
            ops::i32_store8(vm, 0, l58, 4u32, l50)?;
            ops::i32_store(vm, 0, l58, 8u32, l52)?;
            ops::i32_store8(vm, 0, l58, 12u32, l53)?;
            ops::i32_store(vm, 0, l58, 16u32, l55)?;
            ops::i32_store(vm, 0, l58, 20u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
    l60 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l60, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l61, 0i64, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            l62 = ops::i32_eqz(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l63 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l1, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
                    l4 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l66 = l4;
                            l67 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                            l68 = s_i32_0;
                            l69 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                            l71 = l70;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                            l73 = l72;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, l66)?;
                            ops::i32_store8(vm, 0, l74, 4u32, l67)?;
                            ops::i32_store(vm, 0, l74, 8u32, l68)?;
                            ops::i32_store8(vm, 0, l74, 12u32, l69)?;
                            ops::i32_store(vm, 0, l74, 16u32, l71)?;
                            ops::i32_store(vm, 0, l74, 20u32, l73)?;
                            l75 = l74;
                            return Ok(l75);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l76 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                            'blk_11: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l76, 0i64, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l62 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_13: {
                        if ops::i32_eqz(l62) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l4, l16, host)?;
                            l77 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l78 = l4;
                                    l79 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l77, 12u32)?;
                                    l80 = s_i32_0;
                                    l81 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    l83 = l82;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    l85 = l84;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l86 = s_i32_0;
                                    ops::i32_store(vm, 0, l86, 0u32, l78)?;
                                    ops::i32_store8(vm, 0, l86, 4u32, l79)?;
                                    ops::i32_store(vm, 0, l86, 8u32, l80)?;
                                    ops::i32_store8(vm, 0, l86, 12u32, l81)?;
                                    ops::i32_store(vm, 0, l86, 16u32, l83)?;
                                    ops::i32_store(vm, 0, l86, 20u32, l85)?;
                                    l87 = l86;
                                    return Ok(l87);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                            l63 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l16, l62, l63, l60, host)?;
            l60 = s_i32_0;
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l16, l1, l60, l2, 0i32, host)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l89 = l4;
            l90 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            l92 = l91;
            l93 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, l89)?;
            ops::i32_store8(vm, 0, l98, 4u32, l90)?;
            ops::i32_store(vm, 0, l98, 8u32, l92)?;
            ops::i32_store8(vm, 0, l98, 12u32, l93)?;
            ops::i32_store(vm, 0, l98, 16u32, l95)?;
            ops::i32_store(vm, 0, l98, 20u32, l97)?;
            l99 = l98;
            return Ok(l99);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l100 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
    l101 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
    l102 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
    l103 = s_i32_0;
    l104 = 0i32;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l104, l103) != 0 {
                break 'blk_16;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l102, ops::i32_mul(l104, 4i32)), 0u32)?;
            l105 = s_i32_0;
            'blk_18: {
                'blk_19: {
                    if ops::i32_eqz(l2) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l105, 8u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_20: {
                    if s_i32_0 != 0 {
                        break 'blk_18;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 18usize, 24i64, host)?;
                l106 = s_i32_0;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                l107 = s_i32_1;
                ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                ops::i32_store(vm, 0, l107, 4u32, 10i32)?;
                ops::i32_store(vm, 0, l107, 8u32, 10i32)?;
                ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                ops::i64_store(vm, 0, l107, 16u32, 7232614358460819236i64)?;
                ops::i32_store8(vm, 0, l107, 24u32, 99i32)?;
                ops::i32_store8(vm, 0, l107, 25u32, 95i32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l106, l107, host)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l16, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l106, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l106, host)?;
                l108 = s_i32_0;
                s_i32_1 = ops::i32_load8_u(vm, 0, l105, 8u32)?;
                l109 = s_i32_1;
                l110 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l105, 9u32)?;
                l111 = s_i32_1;
                s_i32_1 = ops::i32_load8_u(vm, 0, l105, 10u32)?;
                l112 = s_i32_1;
                l113 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l105, 9u32)?;
                l114 = s_i32_1;
                l115 = l1;
                l116 = l108;
                l117 = l108;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l118 = s_i32_1;
                ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                ops::i32_store(vm, 0, l118, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l118, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l118, 16u32, l117)?;
                l119 = l118;
                s_i32_1 = ops::i32_load(vm, 0, l105, 12u32)?;
                l120 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l105, 16u32)?;
                l121 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l105, 20u32)?;
                l122 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l105, 24u32)?;
                l123 = s_i32_1;
                l124 = l105;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l125 = s_i32_1;
                ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                ops::i32_store(vm, 0, l125, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 16u32, l124)?;
                l126 = l125;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l127 = s_i32_1;
                ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                l128 = l127;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l129 = s_i32_1;
                ops::i32_store8(vm, 0, l129, 0u32, l109)?;
                ops::i32_store8(vm, 0, l129, 1u32, l110)?;
                ops::i32_store8(vm, 0, l129, 2u32, l111)?;
                ops::i32_store8(vm, 0, l129, 3u32, l112)?;
                ops::i32_store8(vm, 0, l129, 4u32, l113)?;
                ops::i32_store8(vm, 0, l129, 5u32, l114)?;
                ops::i32_store(vm, 0, l129, 8u32, l115)?;
                ops::i32_store(vm, 0, l129, 12u32, l116)?;
                ops::i32_store(vm, 0, l129, 16u32, l119)?;
                ops::i32_store(vm, 0, l129, 20u32, l120)?;
                ops::i32_store(vm, 0, l129, 24u32, l121)?;
                ops::i32_store(vm, 0, l129, 28u32, l122)?;
                ops::i32_store(vm, 0, l129, 32u32, l123)?;
                ops::i32_store(vm, 0, l129, 36u32, l126)?;
                ops::i32_store(vm, 0, l129, 40u32, l128)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l100, l129, host)?;
            }
            l104 = ops::i32_add(l104, 1i32);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    l130 = l4;
    l131 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    l133 = l132;
    l134 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    l136 = l135;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l100, host)?;
    l137 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, l130)?;
    ops::i32_store8(vm, 0, l138, 4u32, l131)?;
    ops::i32_store(vm, 0, l138, 8u32, l133)?;
    ops::i32_store8(vm, 0, l138, 12u32, l134)?;
    ops::i32_store(vm, 0, l138, 16u32, l136)?;
    ops::i32_store(vm, 0, l138, 20u32, l137)?;
    l139 = l138;
    return Ok(l139);
    }

    #[inline(never)]
    pub fn f_8632e649eff6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l5 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l7 = l8;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    l14 = l1;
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
                s_i32_0 = ops::i32_load(vm, 0, l18, 28u32)?;
                l19 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                l21 = s_i32_0;
                l22 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l22, l21) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
                        l23 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l23, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l23, host)?;
                            l13 = s_i32_0;
                        }
                        l22 = ops::i32_add(l22, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 20u32)?;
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
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l28, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l28, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l9, l28, host)?;
                                } else {
                                }
                            }
                        }
                        l27 = ops::i32_add(l27, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                l31 = s_i32_0;
                l32 = 0i32;
                'blk_11: {
                    'blk_12: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l32, l31) != 0 {
                            break 'blk_11;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                        l33 = s_i32_0;
                        'blk_13: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l33, host)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l33, host)?;
                                    l11 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l33, host)?;
                                } else {
                                }
                            }
                        }
                        l32 = ops::i32_add(l32, 1i32);
                        continue 'blk_12;
                        break 'blk_12;
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l34 = 0i64;
    l35 = 0i64;
    'blk_15: {
        'blk_16: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            'blk_17: {
                if ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_15;
            }
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_18;
                    }
                    l36 = l34;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                    'blk_20: {
                        if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l37 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l9, l36, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                            s_i32_0 = l39;
                        } else {
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store8(vm, 0, l43, 0u32, l40)?;
                            ops::i32_store(vm, 0, l43, 4u32, l42)?;
                            s_i32_0 = l43;
                        }
                    }
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = l45;
                        } else {
                            break 'blk_18;
                        }
                    }
                    l46 = s_i32_0;
                    l34 = ops::i64_add(l34, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l46, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            continue 'blk_19;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, l46, host)?;
                    l5 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l46, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, s_i32_1, l2, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l48 = l47;
                            l49 = l13;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l48)?;
                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                            l51 = l50;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                    l54 = s_i32_0;
                    l55 = 0i32;
                    'blk_24: {
                        'blk_25: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l55, l54) != 0 {
                                break 'blk_24;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l53, ops::i32_mul(l55, 4i32)), 0u32)?;
                            l56 = s_i32_0;
                            'blk_26: {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l4, l56, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l56, 28u32)?;
                                l57 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                l59 = s_i32_0;
                                l60 = 0i32;
                                'blk_27: {
                                    'blk_28: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l60, l59) != 0 {
                                            break 'blk_27;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l58, ops::i32_mul(l60, 4i32)), 0u32)?;
                                        l61 = s_i32_0;
                                        'blk_29: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l61, host)?;
                                            l12 = s_i32_0;
                                        }
                                        l60 = ops::i32_add(l60, 1i32);
                                        continue 'blk_28;
                                        break 'blk_28;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l56, 20u32)?;
                                l62 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                                l63 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                l64 = s_i32_0;
                                l65 = 0i32;
                                'blk_30: {
                                    'blk_31: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l65, l64) != 0 {
                                            break 'blk_30;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l63, ops::i32_mul(l65, 4i32)), 0u32)?;
                                        l66 = s_i32_0;
                                        'blk_32: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l66, host)?;
                                            'blk_33: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l66, host)?;
                                                    l7 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l9, l66, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l65 = ops::i32_add(l65, 1i32);
                                        continue 'blk_31;
                                        break 'blk_31;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l56, 32u32)?;
                                l67 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
                                l68 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                                l69 = s_i32_0;
                                l70 = 0i32;
                                'blk_34: {
                                    'blk_35: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l70, l69) != 0 {
                                            break 'blk_34;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l68, ops::i32_mul(l70, 4i32)), 0u32)?;
                                        l71 = s_i32_0;
                                        'blk_36: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l71, host)?;
                                            'blk_37: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l71, host)?;
                                                    l11 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l71, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l70 = ops::i32_add(l70, 1i32);
                                        continue 'blk_35;
                                        break 'blk_35;
                                    }
                                }
                            }
                            l55 = ops::i32_add(l55, 1i32);
                            continue 'blk_25;
                            break 'blk_25;
                        }
                    }
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            'blk_38: {
                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l72 = l35;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    'blk_39: {
                        if ops::i64_lt_u(l72, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l73 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l10, l72, host)?;
                            l74 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                            ops::i32_store(vm, 0, l75, 4u32, l74)?;
                            s_i32_0 = l75;
                        } else {
                            l76 = 0i32;
                            l77 = 0i64;
                            l78 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l76)?;
                            ops::i32_store(vm, 0, l81, 4u32, l80)?;
                            s_i32_0 = l81;
                        }
                    }
                    l82 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                            l83 = s_i32_0;
                            s_i32_0 = l83;
                        } else {
                            l84 = 0i64;
                            l85 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l86 = s_i32_0;
                            ops::i64_store(vm, 0, l86, 0u32, l84)?;
                            ops::i64_store(vm, 0, l86, 8u32, l85)?;
                            s_i32_0 = l86;
                        }
                    }
                    l87 = s_i32_0;
                    l35 = ops::i64_add(l35, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l3, l87, l2, l12, host)?;
                    l88 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l88, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 4u32)?;
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l89 = l3;
                            l90 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l91 = s_i32_0;
                            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                            l92 = l91;
                            s_i32_0 = ops::i32_load(vm, 0, l88, 8u32)?;
                            l93 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, l89)?;
                            ops::i32_store8(vm, 0, l94, 4u32, l90)?;
                            ops::i32_store(vm, 0, l94, 8u32, l92)?;
                            ops::i32_store(vm, 0, l94, 12u32, l93)?;
                            l95 = l94;
                            l96 = l13;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l97 = s_i32_0;
                            ops::i32_store(vm, 0, l97, 0u32, l95)?;
                            ops::i32_store(vm, 0, l97, 4u32, l96)?;
                            l98 = l97;
                            return Ok(l98);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 12u32)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l88, 16u32)?;
                            l99 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l99, host)?;
                            'blk_43: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l99, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l9, l99, host)?;
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l88, 20u32)?;
                            l100 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
                            l101 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                            l102 = s_i32_0;
                            l103 = 0i32;
                            'blk_44: {
                                'blk_45: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l103, l102) != 0 {
                                        break 'blk_44;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l101, ops::i32_mul(l103, 4i32)), 0u32)?;
                                    l104 = s_i32_0;
                                    'blk_46: {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l4, l104, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, l104, 28u32)?;
                                        l105 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                                        l106 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
                                        l107 = s_i32_0;
                                        l108 = 0i32;
                                        'blk_47: {
                                            'blk_48: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l108, l107) != 0 {
                                                    break 'blk_47;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l106, ops::i32_mul(l108, 4i32)), 0u32)?;
                                                l109 = s_i32_0;
                                                'blk_49: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l109, host)?;
                                                    l12 = s_i32_0;
                                                }
                                                l108 = ops::i32_add(l108, 1i32);
                                                continue 'blk_48;
                                                break 'blk_48;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l104, 20u32)?;
                                        l110 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                                        l111 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
                                        l112 = s_i32_0;
                                        l113 = 0i32;
                                        'blk_50: {
                                            'blk_51: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l113, l112) != 0 {
                                                    break 'blk_50;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l111, ops::i32_mul(l113, 4i32)), 0u32)?;
                                                l114 = s_i32_0;
                                                'blk_52: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l114, host)?;
                                                    'blk_53: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l114, host)?;
                                                            l7 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l9, l114, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l113 = ops::i32_add(l113, 1i32);
                                                continue 'blk_51;
                                                break 'blk_51;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l104, 32u32)?;
                                        l115 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
                                        l116 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
                                        l117 = s_i32_0;
                                        l118 = 0i32;
                                        'blk_54: {
                                            'blk_55: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l118, l117) != 0 {
                                                    break 'blk_54;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l116, ops::i32_mul(l118, 4i32)), 0u32)?;
                                                l119 = s_i32_0;
                                                'blk_56: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l119, host)?;
                                                    'blk_57: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l119, host)?;
                                                            l11 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l119, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l118 = ops::i32_add(l118, 1i32);
                                                continue 'blk_55;
                                                break 'blk_55;
                                            }
                                        }
                                    }
                                    l103 = ops::i32_add(l103, 1i32);
                                    continue 'blk_45;
                                    break 'blk_45;
                                }
                            }
                        }
                    }
                } else {
                }
            }
            continue 'blk_16;
            break 'blk_16;
        }
    }
    l120 = l3;
    l121 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l4, host)?;
    l122 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l123 = s_i32_0;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    l124 = l123;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, l120)?;
    ops::i32_store8(vm, 0, l125, 4u32, l121)?;
    ops::i32_store(vm, 0, l125, 8u32, l122)?;
    ops::i32_store(vm, 0, l125, 12u32, l124)?;
    l126 = l125;
    l127 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l128 = s_i32_0;
    ops::i32_store(vm, 0, l128, 0u32, l126)?;
    ops::i32_store(vm, 0, l128, 4u32, l127)?;
    l129 = l128;
    return Ok(l129);
    }

    #[inline(never)]
    pub fn f_e29cdabad067(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l17: i64 = 0i64;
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
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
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
    let mut l102: i64 = 0i64;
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
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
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
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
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
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, 0i32, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l4, host)?;
    l6 = s_i32_0;
    l7 = l0;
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
                s_i32_0 = ops::i32_load(vm, 0, l11, 32u32)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                l14 = s_i32_0;
                l15 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l15, l14) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
                        l16 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l16, host)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l17 = 0i64;
                                    'blk_8: {
                                        'blk_9: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l17, l4)) != 0 {
                                                break 'blk_8;
                                            }
                                            l18 = l2;
                                            l19 = l17;
                                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                            'blk_10: {
                                                if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l20 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l18, l19, host)?;
                                                    l21 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                    l22 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                                                    ops::i32_store(vm, 0, l22, 4u32, l21)?;
                                                    s_i32_0 = l22;
                                                } else {
                                                    l23 = 0i32;
                                                    l24 = 0i32;
                                                    l25 = 0i32;
                                                    l26 = 0i32;
                                                    l27 = 0i32;
                                                    l28 = 0i32;
                                                    l29 = 0i32;
                                                    l30 = 0i64;
                                                    l31 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l32 = s_i32_0;
                                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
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
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l42 = s_i32_0;
                                                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                                    l43 = l42;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l44 = s_i32_0;
                                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                                    l45 = l44;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l46 = s_i32_0;
                                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                                    l47 = l46;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l48 = s_i32_0;
                                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                                    l49 = l48;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l50, 0u32, l24)?;
                                                    ops::i32_store8(vm, 0, l50, 1u32, l25)?;
                                                    ops::i32_store8(vm, 0, l50, 2u32, l26)?;
                                                    ops::i32_store8(vm, 0, l50, 3u32, l27)?;
                                                    ops::i32_store8(vm, 0, l50, 4u32, l28)?;
                                                    ops::i32_store8(vm, 0, l50, 5u32, l29)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, l33)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, l35)?;
                                                    ops::i32_store(vm, 0, l50, 16u32, l37)?;
                                                    ops::i32_store(vm, 0, l50, 20u32, l39)?;
                                                    ops::i32_store(vm, 0, l50, 24u32, l41)?;
                                                    ops::i32_store(vm, 0, l50, 28u32, l43)?;
                                                    ops::i32_store(vm, 0, l50, 32u32, l45)?;
                                                    ops::i32_store(vm, 0, l50, 36u32, l47)?;
                                                    ops::i32_store(vm, 0, l50, 40u32, l49)?;
                                                    l51 = l50;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l52, 0u32, l23)?;
                                                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                                                    s_i32_0 = l52;
                                                }
                                            }
                                            vm.deduct_1(host)?;
                                            l53 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                                    l54 = s_i32_0;
                                                    s_i32_0 = l54;
                                                } else {
                                                    break 'blk_8;
                                                }
                                            }
                                            l55 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 5u32)?;
                                            'blk_12: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l55, l16, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l56 = l17;
                                                    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                                    'blk_14: {
                                                        if ops::i64_lt_u(l56, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l57 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l5, l56, host)?;
                                                            l58 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                            l59 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                                                            ops::i32_store8(vm, 0, l59, 1u32, l58)?;
                                                            s_i32_0 = l59;
                                                        } else {
                                                            l60 = 0i32;
                                                            l61 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                            l62 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                                                            ops::i32_store8(vm, 0, l62, 1u32, l61)?;
                                                            s_i32_0 = l62;
                                                        }
                                                    }
                                                    l63 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 1u32)?;
                                                            l64 = s_i32_0;
                                                            s_i32_0 = l64;
                                                        } else {
                                                            s_i32_0 = 1i32;
                                                        }
                                                    }
                                                    l65 = s_i32_0;
                                                    'blk_16: {
                                                        if ops::i32_eqz(l65) != 0 {
                                                            l66 = l17;
                                                            l67 = 1i32;
                                                            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                                            'blk_17: {
                                                                if ops::i64_lt_u(l66, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l5, l66, l67, host)?;
                                                                    l68 = 1i32;
                                                                    l69 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                                    l70 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                                                    ops::i32_store8(vm, 0, l70, 1u32, l69)?;
                                                                    s_i32_0 = l70;
                                                                } else {
                                                                    l71 = 0i32;
                                                                    l72 = 2i32;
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
                                                                } else {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 1u32)?;
                                                                    l75 = s_i32_0;
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l6, l17, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l17 = ops::i64_add(l17, 1i64);
                                            continue 'blk_9;
                                            break 'blk_9;
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l15 = ops::i32_add(l15, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l76 = 0i64;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l76, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_19;
            }
            l77 = l76;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_21: {
                if ops::i64_lt_u(l77, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l78 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l6, l77, host)?;
                    l79 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                    ops::i64_store(vm, 0, l80, 8u32, l79)?;
                    s_i32_0 = l80;
                } else {
                    l81 = 0i32;
                    l82 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store8(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    s_i32_0 = l83;
                }
            }
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l84, 8u32)?;
                    l85 = s_i64_0;
                    s_i64_0 = l85;
                } else {
                    break 'blk_19;
                }
            }
            l86 = s_i64_0;
            l76 = ops::i64_add(l76, 1i64);
            l87 = l3;
            l88 = l86;
            s_i32_1 = ops::i32_load(vm, 0, l87, 4u32)?;
            'blk_23: {
                if ops::i64_lt_u(l88, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l89 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l87, l88, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l89)?;
                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                    s_i32_0 = l91;
                } else {
                    l92 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store8(vm, 0, l95, 0u32, l92)?;
                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                    s_i32_0 = l95;
                }
            }
            l96 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                    l97 = s_i32_0;
                    l98 = l97;
                    s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                    l99 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                    l100 = s_i32_0;
                    l101 = 0i32;
                    'blk_25: {
                        'blk_26: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l101, l100) != 0 {
                                break 'blk_25;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l99, ops::i32_mul(l101, 8i32)), 0u32)?;
                            l102 = s_i64_0;
                            'blk_27: {
                                l103 = l2;
                                l104 = l102;
                                s_i32_1 = ops::i32_load(vm, 0, l103, 4u32)?;
                                'blk_28: {
                                    if ops::i64_lt_u(l104, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l105 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l103, l104, host)?;
                                        l106 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l107 = s_i32_0;
                                        ops::i32_store8(vm, 0, l107, 0u32, l105)?;
                                        ops::i32_store(vm, 0, l107, 4u32, l106)?;
                                        s_i32_0 = l107;
                                    } else {
                                        l108 = 0i32;
                                        l109 = 0i32;
                                        l110 = 0i32;
                                        l111 = 0i32;
                                        l112 = 0i32;
                                        l113 = 0i32;
                                        l114 = 0i32;
                                        l115 = 0i64;
                                        l116 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l117 = s_i32_0;
                                        ops::i64_store(vm, 0, l117, 0u32, l115)?;
                                        ops::i64_store(vm, 0, l117, 8u32, l116)?;
                                        l118 = l117;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l119 = s_i32_0;
                                        ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                        ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                        l120 = l119;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l121 = s_i32_0;
                                        ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                                        ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                                        l122 = l121;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l123 = s_i32_0;
                                        ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                                        ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                                        l124 = l123;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l125 = s_i32_0;
                                        ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                        ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                        l126 = l125;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l127 = s_i32_0;
                                        ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                                        ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                                        l128 = l127;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l129 = s_i32_0;
                                        ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                        ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                        l130 = l129;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l131 = s_i32_0;
                                        ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                        ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                        l132 = l131;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l133 = s_i32_0;
                                        ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                        ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                        l134 = l133;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                        l135 = s_i32_0;
                                        ops::i32_store8(vm, 0, l135, 0u32, l109)?;
                                        ops::i32_store8(vm, 0, l135, 1u32, l110)?;
                                        ops::i32_store8(vm, 0, l135, 2u32, l111)?;
                                        ops::i32_store8(vm, 0, l135, 3u32, l112)?;
                                        ops::i32_store8(vm, 0, l135, 4u32, l113)?;
                                        ops::i32_store8(vm, 0, l135, 5u32, l114)?;
                                        ops::i32_store(vm, 0, l135, 8u32, l118)?;
                                        ops::i32_store(vm, 0, l135, 12u32, l120)?;
                                        ops::i32_store(vm, 0, l135, 16u32, l122)?;
                                        ops::i32_store(vm, 0, l135, 20u32, l124)?;
                                        ops::i32_store(vm, 0, l135, 24u32, l126)?;
                                        ops::i32_store(vm, 0, l135, 28u32, l128)?;
                                        ops::i32_store(vm, 0, l135, 32u32, l130)?;
                                        ops::i32_store(vm, 0, l135, 36u32, l132)?;
                                        ops::i32_store(vm, 0, l135, 40u32, l134)?;
                                        l136 = l135;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l137 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l137, 0u32, l108)?;
                                        ops::i32_store(vm, 0, l137, 4u32, l136)?;
                                        s_i32_0 = l137;
                                    }
                                }
                                l138 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                                'blk_29: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
                                        l139 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l139, 5u32)?;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l140 = s_i32_0;
                                l141 = l102;
                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                'blk_30: {
                                    if ops::i64_lt_u(l141, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l142 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l5, l141, host)?;
                                        l143 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l144 = s_i32_0;
                                        ops::i32_store8(vm, 0, l144, 0u32, l142)?;
                                        ops::i32_store8(vm, 0, l144, 1u32, l143)?;
                                        s_i32_0 = l144;
                                    } else {
                                        l145 = 0i32;
                                        l146 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l147 = s_i32_0;
                                        ops::i32_store8(vm, 0, l147, 0u32, l145)?;
                                        ops::i32_store8(vm, 0, l147, 1u32, l146)?;
                                        s_i32_0 = l147;
                                    }
                                }
                                l148 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l148, 0u32)?;
                                'blk_31: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l148, 1u32)?;
                                        l149 = s_i32_0;
                                        s_i32_0 = l149;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l150 = s_i32_0;
                                'blk_32: {
                                    if ops::i32_eqz(l140) != 0 {
                                        s_i32_0 = ops::i32_eqz(l150);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_33: {
                                    if s_i32_0 != 0 {
                                        l151 = l102;
                                        l152 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                        'blk_34: {
                                            if ops::i64_lt_u(l151, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l5, l151, l152, host)?;
                                                l153 = 1i32;
                                                l154 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l155 = s_i32_0;
                                                ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                ops::i32_store8(vm, 0, l155, 1u32, l154)?;
                                                s_i32_0 = l155;
                                            } else {
                                                l156 = 0i32;
                                                l157 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l158 = s_i32_0;
                                                ops::i32_store8(vm, 0, l158, 0u32, l156)?;
                                                ops::i32_store8(vm, 0, l158, 1u32, l157)?;
                                                s_i32_0 = l158;
                                            }
                                        }
                                        l159 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l159, 0u32)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l159, 1u32)?;
                                                l160 = s_i32_0;
                                            }
                                        }
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l6, l102, host)?;
                                    } else {
                                    }
                                }
                            }
                            l101 = ops::i32_add(l101, 1i32);
                            continue 'blk_26;
                            break 'blk_26;
                        }
                    }
                } else {
                }
            }
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l161 = s_i32_0;
    return Ok(l161);
    }

    #[inline(never)]
    pub fn f_0033e871dc28(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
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
    let mut l119: i64 = 0i64;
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
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, 0i32, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l5 = s_i32_0;
    l6 = l3;
    l7 = l0;
    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            s_i32_0 = l10;
        } else {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l16 = s_i32_0;
            l17 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l19 = s_i32_0;
            l20 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l20, l19) != 0 {
                        break 'blk_3;
                    }
                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 8i32)), 0u32)?;
                    l21 = s_i64_0;
                    'blk_5: {
                        l22 = l2;
                        l23 = l21;
                        s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                        'blk_6: {
                            if ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l24 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l22, l23, host)?;
                                l25 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l26 = s_i32_0;
                                ops::i32_store8(vm, 0, l26, 0u32, l24)?;
                                ops::i32_store(vm, 0, l26, 4u32, l25)?;
                                s_i32_0 = l26;
                            } else {
                                l27 = 0i32;
                                l28 = 0i32;
                                l29 = 0i32;
                                l30 = 0i32;
                                l31 = 0i32;
                                l32 = 0i32;
                                l33 = 0i32;
                                l34 = 0i64;
                                l35 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l36 = s_i32_0;
                                ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                l37 = l36;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l38 = s_i32_0;
                                ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                                ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                                l39 = l38;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l40 = s_i32_0;
                                ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                l41 = l40;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l42 = s_i32_0;
                                ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                l43 = l42;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l44 = s_i32_0;
                                ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                l45 = l44;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l46 = s_i32_0;
                                ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                l47 = l46;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l48 = s_i32_0;
                                ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                l49 = l48;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l50 = s_i32_0;
                                ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                l51 = l50;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l52 = s_i32_0;
                                ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                                ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                                l53 = l52;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                l54 = s_i32_0;
                                ops::i32_store8(vm, 0, l54, 0u32, l28)?;
                                ops::i32_store8(vm, 0, l54, 1u32, l29)?;
                                ops::i32_store8(vm, 0, l54, 2u32, l30)?;
                                ops::i32_store8(vm, 0, l54, 3u32, l31)?;
                                ops::i32_store8(vm, 0, l54, 4u32, l32)?;
                                ops::i32_store8(vm, 0, l54, 5u32, l33)?;
                                ops::i32_store(vm, 0, l54, 8u32, l37)?;
                                ops::i32_store(vm, 0, l54, 12u32, l39)?;
                                ops::i32_store(vm, 0, l54, 16u32, l41)?;
                                ops::i32_store(vm, 0, l54, 20u32, l43)?;
                                ops::i32_store(vm, 0, l54, 24u32, l45)?;
                                ops::i32_store(vm, 0, l54, 28u32, l47)?;
                                ops::i32_store(vm, 0, l54, 32u32, l49)?;
                                ops::i32_store(vm, 0, l54, 36u32, l51)?;
                                ops::i32_store(vm, 0, l54, 40u32, l53)?;
                                l55 = l54;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                l56 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store8(vm, 0, l56, 0u32, l27)?;
                                ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                s_i32_0 = l56;
                            }
                        }
                        l57 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l58, 5u32)?;
                            } else {
                                s_i32_0 = 1i32;
                            }
                        }
                        l59 = s_i32_0;
                        l60 = l21;
                        s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l61 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l4, l60, host)?;
                                l62 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                l63 = s_i32_0;
                                ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                ops::i32_store8(vm, 0, l63, 1u32, l62)?;
                                s_i32_0 = l63;
                            } else {
                                l64 = 0i32;
                                l65 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                l66 = s_i32_0;
                                ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                                ops::i32_store8(vm, 0, l66, 1u32, l65)?;
                                s_i32_0 = l66;
                            }
                        }
                        l67 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l67, 1u32)?;
                                l68 = s_i32_0;
                                s_i32_0 = l68;
                            } else {
                                s_i32_0 = 1i32;
                            }
                        }
                        l69 = s_i32_0;
                        'blk_10: {
                            if ops::i32_eqz(l59) != 0 {
                                s_i32_0 = ops::i32_eqz(l69);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_11: {
                            if s_i32_0 != 0 {
                                l70 = l21;
                                l71 = 1i32;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_12: {
                                    if ops::i64_lt_u(l70, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l4, l70, l71, host)?;
                                        l72 = 1i32;
                                        l73 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l74 = s_i32_0;
                                        ops::i32_store8(vm, 0, l74, 0u32, l72)?;
                                        ops::i32_store8(vm, 0, l74, 1u32, l73)?;
                                        s_i32_0 = l74;
                                    } else {
                                        l75 = 0i32;
                                        l76 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l77 = s_i32_0;
                                        ops::i32_store8(vm, 0, l77, 0u32, l75)?;
                                        ops::i32_store8(vm, 0, l77, 1u32, l76)?;
                                        s_i32_0 = l77;
                                    }
                                }
                                l78 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l78, 1u32)?;
                                        l79 = s_i32_0;
                                    }
                                }
                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l5, l21, host)?;
                            } else {
                            }
                        }
                    }
                    l20 = ops::i32_add(l20, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
        } else {
        }
    }
    l80 = 0i64;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l80, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_14;
            }
            l81 = l80;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l82 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l5, l81, host)?;
                    l83 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                    s_i32_0 = l84;
                } else {
                    l85 = 0i32;
                    l86 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    s_i32_0 = l87;
                }
            }
            l88 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l88, 8u32)?;
                    l89 = s_i64_0;
                    s_i64_0 = l89;
                } else {
                    break 'blk_14;
                }
            }
            l90 = s_i64_0;
            l80 = ops::i64_add(l80, 1i64);
            l91 = l3;
            l92 = l90;
            s_i32_1 = ops::i32_load(vm, 0, l91, 4u32)?;
            'blk_18: {
                if ops::i64_lt_u(l92, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l93 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l91, l92, host)?;
                    l94 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                    s_i32_0 = l95;
                } else {
                    l96 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    l98 = l97;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store8(vm, 0, l99, 0u32, l96)?;
                    ops::i32_store(vm, 0, l99, 4u32, l98)?;
                    s_i32_0 = l99;
                }
            }
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                    l101 = s_i32_0;
                    l102 = l101;
                    s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
                    l103 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l102, 4u32)?;
                    l104 = s_i32_0;
                    l105 = 0i32;
                    'blk_20: {
                        'blk_21: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l105, l104) != 0 {
                                break 'blk_20;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l103, ops::i32_mul(l105, 8i32)), 0u32)?;
                            l106 = s_i64_0;
                            'blk_22: {
                                l107 = l2;
                                l108 = l106;
                                s_i32_1 = ops::i32_load(vm, 0, l107, 4u32)?;
                                'blk_23: {
                                    if ops::i64_lt_u(l108, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l109 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l107, l108, host)?;
                                        l110 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                        l111 = s_i32_0;
                                        ops::i32_store8(vm, 0, l111, 0u32, l109)?;
                                        ops::i32_store(vm, 0, l111, 4u32, l110)?;
                                        s_i32_0 = l111;
                                    } else {
                                        l112 = 0i32;
                                        l113 = 0i32;
                                        l114 = 0i32;
                                        l115 = 0i32;
                                        l116 = 0i32;
                                        l117 = 0i32;
                                        l118 = 0i32;
                                        l119 = 0i64;
                                        l120 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l121 = s_i32_0;
                                        ops::i64_store(vm, 0, l121, 0u32, l119)?;
                                        ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                        l122 = l121;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l123 = s_i32_0;
                                        ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                                        ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                                        l124 = l123;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l125 = s_i32_0;
                                        ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                        ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                        l126 = l125;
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
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l131 = s_i32_0;
                                        ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                        ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                        l132 = l131;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l133 = s_i32_0;
                                        ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                        ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                        l134 = l133;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l135 = s_i32_0;
                                        ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                                        ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                                        l136 = l135;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l137 = s_i32_0;
                                        ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                        ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                        l138 = l137;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                        l139 = s_i32_0;
                                        ops::i32_store8(vm, 0, l139, 0u32, l113)?;
                                        ops::i32_store8(vm, 0, l139, 1u32, l114)?;
                                        ops::i32_store8(vm, 0, l139, 2u32, l115)?;
                                        ops::i32_store8(vm, 0, l139, 3u32, l116)?;
                                        ops::i32_store8(vm, 0, l139, 4u32, l117)?;
                                        ops::i32_store8(vm, 0, l139, 5u32, l118)?;
                                        ops::i32_store(vm, 0, l139, 8u32, l122)?;
                                        ops::i32_store(vm, 0, l139, 12u32, l124)?;
                                        ops::i32_store(vm, 0, l139, 16u32, l126)?;
                                        ops::i32_store(vm, 0, l139, 20u32, l128)?;
                                        ops::i32_store(vm, 0, l139, 24u32, l130)?;
                                        ops::i32_store(vm, 0, l139, 28u32, l132)?;
                                        ops::i32_store(vm, 0, l139, 32u32, l134)?;
                                        ops::i32_store(vm, 0, l139, 36u32, l136)?;
                                        ops::i32_store(vm, 0, l139, 40u32, l138)?;
                                        l140 = l139;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                        l141 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l141, 0u32, l112)?;
                                        ops::i32_store(vm, 0, l141, 4u32, l140)?;
                                        s_i32_0 = l141;
                                    }
                                }
                                l142 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
                                'blk_24: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
                                        l143 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l143, 5u32)?;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l144 = s_i32_0;
                                l145 = l106;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_25: {
                                    if ops::i64_lt_u(l145, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l146 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l4, l145, host)?;
                                        l147 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l148 = s_i32_0;
                                        ops::i32_store8(vm, 0, l148, 0u32, l146)?;
                                        ops::i32_store8(vm, 0, l148, 1u32, l147)?;
                                        s_i32_0 = l148;
                                    } else {
                                        l149 = 0i32;
                                        l150 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                        l151 = s_i32_0;
                                        ops::i32_store8(vm, 0, l151, 0u32, l149)?;
                                        ops::i32_store8(vm, 0, l151, 1u32, l150)?;
                                        s_i32_0 = l151;
                                    }
                                }
                                l152 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l152, 1u32)?;
                                        l153 = s_i32_0;
                                        s_i32_0 = l153;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l154 = s_i32_0;
                                'blk_27: {
                                    if ops::i32_eqz(l144) != 0 {
                                        s_i32_0 = ops::i32_eqz(l154);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_28: {
                                    if s_i32_0 != 0 {
                                        l155 = l106;
                                        l156 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                        'blk_29: {
                                            if ops::i64_lt_u(l155, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l4, l155, l156, host)?;
                                                l157 = 1i32;
                                                l158 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                                l159 = s_i32_0;
                                                ops::i32_store8(vm, 0, l159, 0u32, l157)?;
                                                ops::i32_store8(vm, 0, l159, 1u32, l158)?;
                                                s_i32_0 = l159;
                                            } else {
                                                l160 = 0i32;
                                                l161 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                                l162 = s_i32_0;
                                                ops::i32_store8(vm, 0, l162, 0u32, l160)?;
                                                ops::i32_store8(vm, 0, l162, 1u32, l161)?;
                                                s_i32_0 = l162;
                                            }
                                        }
                                        l163 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l163, 0u32)?;
                                        'blk_30: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l163, 1u32)?;
                                                l164 = s_i32_0;
                                            }
                                        }
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l5, l106, host)?;
                                    } else {
                                    }
                                }
                            }
                            l105 = ops::i32_add(l105, 1i32);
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
    l165 = s_i32_0;
    return Ok(l165);
    }

    #[inline(never)]
    pub fn f_0a2ec038fe0c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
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
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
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
    let mut l166: i64 = 0i64;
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
    let mut l202: i64 = 0i64;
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
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i64 = 0i64;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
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
    let mut l286: i64 = 0i64;
    let mut l287: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, l3, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, -1i64, l3, host)?;
    l7 = s_i32_0;
    l8 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l3)) != 0 {
                break 'blk_1;
            }
            l9 = l2;
            l10 = l8;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l11 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    s_i32_0 = l13;
                } else {
                    l14 = 0i32;
                    l15 = 0i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 0i32;
                    l19 = 0i32;
                    l20 = 0i32;
                    l21 = 0i64;
                    l22 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l15)?;
                    ops::i32_store8(vm, 0, l41, 1u32, l16)?;
                    ops::i32_store8(vm, 0, l41, 2u32, l17)?;
                    ops::i32_store8(vm, 0, l41, 3u32, l18)?;
                    ops::i32_store8(vm, 0, l41, 4u32, l19)?;
                    ops::i32_store8(vm, 0, l41, 5u32, l20)?;
                    ops::i32_store(vm, 0, l41, 8u32, l24)?;
                    ops::i32_store(vm, 0, l41, 12u32, l26)?;
                    ops::i32_store(vm, 0, l41, 16u32, l28)?;
                    ops::i32_store(vm, 0, l41, 20u32, l30)?;
                    ops::i32_store(vm, 0, l41, 24u32, l32)?;
                    ops::i32_store(vm, 0, l41, 28u32, l34)?;
                    ops::i32_store(vm, 0, l41, 32u32, l36)?;
                    ops::i32_store(vm, 0, l41, 36u32, l38)?;
                    ops::i32_store(vm, 0, l41, 40u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store8(vm, 0, l43, 0u32, l14)?;
                    ops::i32_store(vm, 0, l43, 4u32, l42)?;
                    s_i32_0 = l43;
                }
            }
            vm.deduct_1(host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l46 = s_i32_0;
            'blk_5: {
                if l46 != 0 {
                    s_i32_0 = dispatch.call_p_i64_i64_i32_i32_ret_i32(vm, c_map, 6usize, l8, l3, l2, l4, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    l49 = s_i32_0;
                    l50 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l50, l49) != 0 {
                                break 'blk_6;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l48, ops::i32_mul(l50, 8i32)), 0u32)?;
                            l51 = s_i64_0;
                            'blk_8: {
                                l52 = l51;
                                s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                                'blk_9: {
                                    if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l53 = 1i32;
                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l6, l52, host)?;
                                        l54 = s_i64_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l55 = s_i32_0;
                                        ops::i32_store8(vm, 0, l55, 0u32, l53)?;
                                        ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                        s_i32_0 = l55;
                                    } else {
                                        l56 = 0i32;
                                        l57 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l58 = s_i32_0;
                                        ops::i32_store8(vm, 0, l58, 0u32, l56)?;
                                        ops::i64_store(vm, 0, l58, 8u32, l57)?;
                                        s_i32_0 = l58;
                                    }
                                }
                                l59 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                                'blk_10: {
                                    if s_i32_0 != 0 {
                                        s_i64_0 = ops::i64_load(vm, 0, l59, 8u32)?;
                                        l60 = s_i64_0;
                                        s_i64_0 = l60;
                                    } else {
                                        s_i64_0 = 0i64;
                                    }
                                }
                                l61 = s_i64_0;
                                l62 = l51;
                                l63 = ops::i64_add(l61, 1i64);
                                s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l62, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, l62, l63, host)?;
                                        l64 = 1i32;
                                        l65 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l66 = s_i32_0;
                                        ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                                        ops::i32_store8(vm, 0, l66, 1u32, l65)?;
                                        s_i32_0 = l66;
                                    } else {
                                        l67 = 0i32;
                                        l68 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l69 = s_i32_0;
                                        ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                        ops::i32_store8(vm, 0, l69, 1u32, l68)?;
                                        s_i32_0 = l69;
                                    }
                                }
                                l70 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l70, 1u32)?;
                                        l71 = s_i32_0;
                                    }
                                }
                                'blk_13: {
                                    if ops::i64_eq(l61, 0i64) != 0 {
                                        l72 = l51;
                                        l73 = l8;
                                        s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                        'blk_14: {
                                            if ops::i64_lt_u(l72, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l7, l72, l73, host)?;
                                                l74 = 1i32;
                                                l75 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l76 = s_i32_0;
                                                ops::i32_store8(vm, 0, l76, 0u32, l74)?;
                                                ops::i32_store8(vm, 0, l76, 1u32, l75)?;
                                                s_i32_0 = l76;
                                            } else {
                                                l77 = 0i32;
                                                l78 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l79 = s_i32_0;
                                                ops::i32_store8(vm, 0, l79, 0u32, l77)?;
                                                ops::i32_store8(vm, 0, l79, 1u32, l78)?;
                                                s_i32_0 = l79;
                                            }
                                        }
                                        l80 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
                                        'blk_15: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l80, 1u32)?;
                                                l81 = s_i32_0;
                                            }
                                        }
                                    } else {
                                    }
                                }
                            }
                            l50 = ops::i32_add(l50, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                } else {
                }
            }
            l8 = ops::i64_add(l8, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, -1i64, l3, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, 0i32, l3, host)?;
    l83 = s_i32_0;
    l84 = 0i64;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l84, l3)) != 0 {
                break 'blk_16;
            }
            l85 = l2;
            l86 = l84;
            s_i32_1 = ops::i32_load(vm, 0, l85, 4u32)?;
            'blk_18: {
                if ops::i64_lt_u(l86, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l87 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l85, l86, host)?;
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store8(vm, 0, l89, 0u32, l87)?;
                    ops::i32_store(vm, 0, l89, 4u32, l88)?;
                    s_i32_0 = l89;
                } else {
                    l90 = 0i32;
                    l91 = 0i32;
                    l92 = 0i32;
                    l93 = 0i32;
                    l94 = 0i32;
                    l95 = 0i32;
                    l96 = 0i32;
                    l97 = 0i64;
                    l98 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i64_store(vm, 0, l99, 0u32, l97)?;
                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                    l100 = l99;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l107 = s_i32_0;
                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                    l108 = l107;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l109 = s_i32_0;
                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                    l110 = l109;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    l112 = l111;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                    l114 = l113;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    l116 = l115;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l117 = s_i32_0;
                    ops::i32_store8(vm, 0, l117, 0u32, l91)?;
                    ops::i32_store8(vm, 0, l117, 1u32, l92)?;
                    ops::i32_store8(vm, 0, l117, 2u32, l93)?;
                    ops::i32_store8(vm, 0, l117, 3u32, l94)?;
                    ops::i32_store8(vm, 0, l117, 4u32, l95)?;
                    ops::i32_store8(vm, 0, l117, 5u32, l96)?;
                    ops::i32_store(vm, 0, l117, 8u32, l100)?;
                    ops::i32_store(vm, 0, l117, 12u32, l102)?;
                    ops::i32_store(vm, 0, l117, 16u32, l104)?;
                    ops::i32_store(vm, 0, l117, 20u32, l106)?;
                    ops::i32_store(vm, 0, l117, 24u32, l108)?;
                    ops::i32_store(vm, 0, l117, 28u32, l110)?;
                    ops::i32_store(vm, 0, l117, 32u32, l112)?;
                    ops::i32_store(vm, 0, l117, 36u32, l114)?;
                    ops::i32_store(vm, 0, l117, 40u32, l116)?;
                    l118 = l117;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store8(vm, 0, l119, 0u32, l90)?;
                    ops::i32_store(vm, 0, l119, 4u32, l118)?;
                    s_i32_0 = l119;
                }
            }
            vm.deduct_1(host)?;
            l120 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                    l121 = s_i32_0;
                    s_i32_0 = l121;
                } else {
                    break 'blk_16;
                }
            }
            l122 = s_i32_0;
            l123 = l5;
            l124 = l84;
            s_i32_1 = ops::i32_load(vm, 0, l123, 4u32)?;
            'blk_20: {
                if ops::i64_lt_u(l124, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l125 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l123, l124, host)?;
                    l126 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store8(vm, 0, l127, 0u32, l125)?;
                    ops::i32_store8(vm, 0, l127, 1u32, l126)?;
                    s_i32_0 = l127;
                } else {
                    l128 = 0i32;
                    l129 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l130 = s_i32_0;
                    ops::i32_store8(vm, 0, l130, 0u32, l128)?;
                    ops::i32_store8(vm, 0, l130, 1u32, l129)?;
                    s_i32_0 = l130;
                }
            }
            l131 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l131, 0u32)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 1u32)?;
                    l132 = s_i32_0;
                    s_i32_0 = l132;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l133 = s_i32_0;
            l134 = l84;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_22: {
                if ops::i64_lt_u(l134, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l135 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l6, l134, host)?;
                    l136 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l137 = s_i32_0;
                    ops::i32_store8(vm, 0, l137, 0u32, l135)?;
                    ops::i64_store(vm, 0, l137, 8u32, l136)?;
                    s_i32_0 = l137;
                } else {
                    l138 = 0i32;
                    l139 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l140 = s_i32_0;
                    ops::i32_store8(vm, 0, l140, 0u32, l138)?;
                    ops::i64_store(vm, 0, l140, 8u32, l139)?;
                    s_i32_0 = l140;
                }
            }
            l141 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l141, 8u32)?;
                    l142 = s_i64_0;
                    s_i64_0 = l142;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l143 = s_i64_0;
            l144 = l84;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            'blk_24: {
                if ops::i64_lt_u(l144, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l145 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l7, l144, host)?;
                    l146 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store8(vm, 0, l147, 0u32, l145)?;
                    ops::i64_store(vm, 0, l147, 8u32, l146)?;
                    s_i32_0 = l147;
                } else {
                    l148 = 0i32;
                    l149 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store8(vm, 0, l150, 0u32, l148)?;
                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                    s_i32_0 = l150;
                }
            }
            l151 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l151, 0u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l151, 8u32)?;
                    l152 = s_i64_0;
                    s_i64_0 = l152;
                } else {
                    s_i64_0 = -1i64;
                }
            }
            l153 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 5u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    'blk_27: {
                        if ops::i32_eqz(l133) != 0 {
                            'blk_28: {
                                if ops::i64_eq(l143, 1i64) != 0 {
                                    s_i32_0 = ops::i64_ne(l153, -1i64);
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
                    l154 = l2;
                    l155 = l153;
                    s_i32_1 = ops::i32_load(vm, 0, l154, 4u32)?;
                    'blk_30: {
                        if ops::i64_lt_u(l155, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l156 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l154, l155, host)?;
                            l157 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l158 = s_i32_0;
                            ops::i32_store8(vm, 0, l158, 0u32, l156)?;
                            ops::i32_store(vm, 0, l158, 4u32, l157)?;
                            s_i32_0 = l158;
                        } else {
                            l159 = 0i32;
                            l160 = 0i32;
                            l161 = 0i32;
                            l162 = 0i32;
                            l163 = 0i32;
                            l164 = 0i32;
                            l165 = 0i32;
                            l166 = 0i64;
                            l167 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l168 = s_i32_0;
                            ops::i64_store(vm, 0, l168, 0u32, l166)?;
                            ops::i64_store(vm, 0, l168, 8u32, l167)?;
                            l169 = l168;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l170 = s_i32_0;
                            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                            l171 = l170;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l172 = s_i32_0;
                            ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                            ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                            l173 = l172;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l174 = s_i32_0;
                            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                            l175 = l174;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l176 = s_i32_0;
                            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                            l177 = l176;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l178 = s_i32_0;
                            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                            ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                            l179 = l178;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l180 = s_i32_0;
                            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                            ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                            l181 = l180;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l182 = s_i32_0;
                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                            ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                            l183 = l182;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l184 = s_i32_0;
                            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                            l185 = l184;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l186 = s_i32_0;
                            ops::i32_store8(vm, 0, l186, 0u32, l160)?;
                            ops::i32_store8(vm, 0, l186, 1u32, l161)?;
                            ops::i32_store8(vm, 0, l186, 2u32, l162)?;
                            ops::i32_store8(vm, 0, l186, 3u32, l163)?;
                            ops::i32_store8(vm, 0, l186, 4u32, l164)?;
                            ops::i32_store8(vm, 0, l186, 5u32, l165)?;
                            ops::i32_store(vm, 0, l186, 8u32, l169)?;
                            ops::i32_store(vm, 0, l186, 12u32, l171)?;
                            ops::i32_store(vm, 0, l186, 16u32, l173)?;
                            ops::i32_store(vm, 0, l186, 20u32, l175)?;
                            ops::i32_store(vm, 0, l186, 24u32, l177)?;
                            ops::i32_store(vm, 0, l186, 28u32, l179)?;
                            ops::i32_store(vm, 0, l186, 32u32, l181)?;
                            ops::i32_store(vm, 0, l186, 36u32, l183)?;
                            ops::i32_store(vm, 0, l186, 40u32, l185)?;
                            l187 = l186;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l188 = s_i32_0;
                            ops::i32_store8(vm, 0, l188, 0u32, l159)?;
                            ops::i32_store(vm, 0, l188, 4u32, l187)?;
                            s_i32_0 = l188;
                        }
                    }
                    l189 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l189, 0u32)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
                            l190 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l191 = s_i32_0;
                    'blk_32: {
                        if l191 != 0 {
                            l192 = l84;
                            l193 = l153;
                            s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                            'blk_33: {
                                if ops::i64_lt_u(l192, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l82, l192, l193, host)?;
                                    l194 = 1i32;
                                    l195 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l196 = s_i32_0;
                                    ops::i32_store8(vm, 0, l196, 0u32, l194)?;
                                    ops::i32_store8(vm, 0, l196, 1u32, l195)?;
                                    s_i32_0 = l196;
                                } else {
                                    l197 = 0i32;
                                    l198 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l199 = s_i32_0;
                                    ops::i32_store8(vm, 0, l199, 0u32, l197)?;
                                    ops::i32_store8(vm, 0, l199, 1u32, l198)?;
                                    s_i32_0 = l199;
                                }
                            }
                            l200 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l200, 0u32)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l200, 1u32)?;
                                    l201 = s_i32_0;
                                }
                            }
                            l202 = l84;
                            l203 = 1i32;
                            s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
                            'blk_35: {
                                if ops::i64_lt_u(l202, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l83, l202, l203, host)?;
                                    l204 = 1i32;
                                    l205 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l206 = s_i32_0;
                                    ops::i32_store8(vm, 0, l206, 0u32, l204)?;
                                    ops::i32_store8(vm, 0, l206, 1u32, l205)?;
                                    s_i32_0 = l206;
                                } else {
                                    l207 = 0i32;
                                    l208 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l209 = s_i32_0;
                                    ops::i32_store8(vm, 0, l209, 0u32, l207)?;
                                    ops::i32_store8(vm, 0, l209, 1u32, l208)?;
                                    s_i32_0 = l209;
                                }
                            }
                            l210 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l210, 0u32)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l210, 1u32)?;
                                    l211 = s_i32_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l84 = ops::i64_add(l84, 1i64);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l3, host)?;
    l212 = s_i32_0;
    l213 = 0i64;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l213, l3)) != 0 {
                break 'blk_37;
            }
            l214 = l213;
            s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
            'blk_39: {
                if ops::i64_lt_u(l214, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l215 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l83, l214, host)?;
                    l216 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l217 = s_i32_0;
                    ops::i32_store8(vm, 0, l217, 0u32, l215)?;
                    ops::i32_store8(vm, 0, l217, 1u32, l216)?;
                    s_i32_0 = l217;
                } else {
                    l218 = 0i32;
                    l219 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l220 = s_i32_0;
                    ops::i32_store8(vm, 0, l220, 0u32, l218)?;
                    ops::i32_store8(vm, 0, l220, 1u32, l219)?;
                    s_i32_0 = l220;
                }
            }
            l221 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l221, 0u32)?;
            'blk_40: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l221, 1u32)?;
                    l222 = s_i32_0;
                    s_i32_0 = l222;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l223 = s_i32_0;
            'blk_41: {
                if ops::i32_eqz(l223) != 0 {
                    l224 = l2;
                    l225 = l213;
                    s_i32_1 = ops::i32_load(vm, 0, l224, 4u32)?;
                    'blk_42: {
                        if ops::i64_lt_u(l225, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l226 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l224, l225, host)?;
                            l227 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l228 = s_i32_0;
                            ops::i32_store8(vm, 0, l228, 0u32, l226)?;
                            ops::i32_store(vm, 0, l228, 4u32, l227)?;
                            s_i32_0 = l228;
                        } else {
                            l229 = 0i32;
                            l230 = 0i32;
                            l231 = 0i32;
                            l232 = 0i32;
                            l233 = 0i32;
                            l234 = 0i32;
                            l235 = 0i32;
                            l236 = 0i64;
                            l237 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l238 = s_i32_0;
                            ops::i64_store(vm, 0, l238, 0u32, l236)?;
                            ops::i64_store(vm, 0, l238, 8u32, l237)?;
                            l239 = l238;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l240 = s_i32_0;
                            ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                            ops::i32_store(vm, 0, l240, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l240, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                            l241 = l240;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l242 = s_i32_0;
                            ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
                            ops::i32_store(vm, 0, l242, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l242, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
                            l243 = l242;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l244 = s_i32_0;
                            ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
                            ops::i32_store(vm, 0, l244, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l244, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
                            l245 = l244;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l246 = s_i32_0;
                            ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
                            ops::i32_store(vm, 0, l246, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l246, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
                            l247 = l246;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l248 = s_i32_0;
                            ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
                            ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
                            l249 = l248;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l250 = s_i32_0;
                            ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                            ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                            l251 = l250;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l252 = s_i32_0;
                            ops::i32_store(vm, 0, l252, 0u32, ops::i32_add(l252, 16i32))?;
                            ops::i32_store(vm, 0, l252, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l252, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l252, 12u32, 1i32)?;
                            l253 = l252;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l254 = s_i32_0;
                            ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
                            ops::i32_store(vm, 0, l254, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l254, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
                            l255 = l254;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l256 = s_i32_0;
                            ops::i32_store8(vm, 0, l256, 0u32, l230)?;
                            ops::i32_store8(vm, 0, l256, 1u32, l231)?;
                            ops::i32_store8(vm, 0, l256, 2u32, l232)?;
                            ops::i32_store8(vm, 0, l256, 3u32, l233)?;
                            ops::i32_store8(vm, 0, l256, 4u32, l234)?;
                            ops::i32_store8(vm, 0, l256, 5u32, l235)?;
                            ops::i32_store(vm, 0, l256, 8u32, l239)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l256, 12u32, l241)?;
                            ops::i32_store(vm, 0, l256, 16u32, l243)?;
                            ops::i32_store(vm, 0, l256, 20u32, l245)?;
                            ops::i32_store(vm, 0, l256, 24u32, l247)?;
                            ops::i32_store(vm, 0, l256, 28u32, l249)?;
                            ops::i32_store(vm, 0, l256, 32u32, l251)?;
                            ops::i32_store(vm, 0, l256, 36u32, l253)?;
                            ops::i32_store(vm, 0, l256, 40u32, l255)?;
                            l257 = l256;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l258 = s_i32_0;
                            ops::i32_store8(vm, 0, l258, 0u32, l229)?;
                            ops::i32_store(vm, 0, l258, 4u32, l257)?;
                            s_i32_0 = l258;
                        }
                    }
                    l259 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l259, 0u32)?;
                    'blk_43: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l259, 4u32)?;
                            l260 = s_i32_0;
                            s_i32_0 = l260;
                        } else {
                            break 'blk_37;
                        }
                    }
                    l261 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
                    l262 = s_i32_0;
                    l263 = 0i64;
                    'blk_44: {
                        'blk_45: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l263, l3)) != 0 {
                                break 'blk_44;
                            }
                            l264 = l263;
                            s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                            'blk_46: {
                                if ops::i64_lt_u(l264, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l265 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l82, l264, host)?;
                                    l266 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l267 = s_i32_0;
                                    ops::i32_store8(vm, 0, l267, 0u32, l265)?;
                                    ops::i64_store(vm, 0, l267, 8u32, l266)?;
                                    s_i32_0 = l267;
                                } else {
                                    l268 = 0i32;
                                    l269 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l270 = s_i32_0;
                                    ops::i32_store8(vm, 0, l270, 0u32, l268)?;
                                    ops::i64_store(vm, 0, l270, 8u32, l269)?;
                                    s_i32_0 = l270;
                                }
                            }
                            l271 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l271, 0u32)?;
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l271, 8u32)?;
                                    l272 = s_i64_0;
                                    s_i64_0 = l272;
                                } else {
                                    s_i64_0 = -1i64;
                                }
                            }
                            l273 = s_i64_0;
                            'blk_48: {
                                if ops::i64_eq(l273, l213) != 0 {
                                    l274 = l2;
                                    l275 = l263;
                                    s_i32_1 = ops::i32_load(vm, 0, l274, 4u32)?;
                                    'blk_49: {
                                        if ops::i64_lt_u(l275, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l276 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l274, l275, host)?;
                                            l277 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                            l278 = s_i32_0;
                                            ops::i32_store8(vm, 0, l278, 0u32, l276)?;
                                            ops::i32_store(vm, 0, l278, 4u32, l277)?;
                                            s_i32_0 = l278;
                                        } else {
                                            l279 = 0i32;
                                            l280 = 0i32;
                                            l281 = 0i32;
                                            l282 = 0i32;
                                            l283 = 0i32;
                                            l284 = 0i32;
                                            l285 = 0i32;
                                            l286 = 0i64;
                                            l287 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l288 = s_i32_0;
                                            ops::i64_store(vm, 0, l288, 0u32, l286)?;
                                            ops::i64_store(vm, 0, l288, 8u32, l287)?;
                                            l289 = l288;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l290 = s_i32_0;
                                            ops::i32_store(vm, 0, l290, 0u32, ops::i32_add(l290, 16i32))?;
                                            ops::i32_store(vm, 0, l290, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l290, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l290, 12u32, 1i32)?;
                                            l291 = l290;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l292 = s_i32_0;
                                            ops::i32_store(vm, 0, l292, 0u32, ops::i32_add(l292, 16i32))?;
                                            ops::i32_store(vm, 0, l292, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l292, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l292, 12u32, 1i32)?;
                                            l293 = l292;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l294 = s_i32_0;
                                            ops::i32_store(vm, 0, l294, 0u32, ops::i32_add(l294, 16i32))?;
                                            ops::i32_store(vm, 0, l294, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l294, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l294, 12u32, 1i32)?;
                                            l295 = l294;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l296 = s_i32_0;
                                            ops::i32_store(vm, 0, l296, 0u32, ops::i32_add(l296, 16i32))?;
                                            ops::i32_store(vm, 0, l296, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l296, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l296, 12u32, 1i32)?;
                                            l297 = l296;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l298 = s_i32_0;
                                            ops::i32_store(vm, 0, l298, 0u32, ops::i32_add(l298, 16i32))?;
                                            ops::i32_store(vm, 0, l298, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l298, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l298, 12u32, 1i32)?;
                                            l299 = l298;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l300 = s_i32_0;
                                            ops::i32_store(vm, 0, l300, 0u32, ops::i32_add(l300, 16i32))?;
                                            ops::i32_store(vm, 0, l300, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l300, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l300, 12u32, 1i32)?;
                                            l301 = l300;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l302 = s_i32_0;
                                            ops::i32_store(vm, 0, l302, 0u32, ops::i32_add(l302, 16i32))?;
                                            ops::i32_store(vm, 0, l302, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l302, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l302, 12u32, 1i32)?;
                                            l303 = l302;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l304 = s_i32_0;
                                            ops::i32_store(vm, 0, l304, 0u32, ops::i32_add(l304, 16i32))?;
                                            ops::i32_store(vm, 0, l304, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l304, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l304, 12u32, 1i32)?;
                                            l305 = l304;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                            l306 = s_i32_0;
                                            ops::i32_store8(vm, 0, l306, 0u32, l280)?;
                                            ops::i32_store8(vm, 0, l306, 1u32, l281)?;
                                            ops::i32_store8(vm, 0, l306, 2u32, l282)?;
                                            ops::i32_store8(vm, 0, l306, 3u32, l283)?;
                                            ops::i32_store8(vm, 0, l306, 4u32, l284)?;
                                            ops::i32_store8(vm, 0, l306, 5u32, l285)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l306, 8u32, l289)?;
                                            ops::i32_store(vm, 0, l306, 12u32, l291)?;
                                            ops::i32_store(vm, 0, l306, 16u32, l293)?;
                                            ops::i32_store(vm, 0, l306, 20u32, l295)?;
                                            ops::i32_store(vm, 0, l306, 24u32, l297)?;
                                            ops::i32_store(vm, 0, l306, 28u32, l299)?;
                                            ops::i32_store(vm, 0, l306, 32u32, l301)?;
                                            ops::i32_store(vm, 0, l306, 36u32, l303)?;
                                            ops::i32_store(vm, 0, l306, 40u32, l305)?;
                                            l307 = l306;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                            l308 = s_i32_0;
                                            ops::i32_store8(vm, 0, l308, 0u32, l279)?;
                                            ops::i32_store(vm, 0, l308, 4u32, l307)?;
                                            s_i32_0 = l308;
                                        }
                                    }
                                    l309 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l309, 0u32)?;
                                    'blk_50: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l309, 4u32)?;
                                            l310 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l262, l310, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l263 = ops::i64_add(l263, 1i64);
                            continue 'blk_45;
                            break 'blk_45;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l262, 4u32)?;
                    'blk_51: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l212, l261, host)?;
                        } else {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l262, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l261, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l212, s_i32_1, host)?;
                        }
                    }
                } else {
                }
            }
            l213 = ops::i64_add(l213, 1i64);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l212, host)?;
    l311 = s_i32_0;
    return Ok(l311);
    }

    #[inline(never)]
    pub fn f_368ecd2ab853(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, 0i32, l1, host)?;
            l5 = s_i32_0;
            l6 = l4;
            l7 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l6, l7, host)?;
                    l8 = 1i32;
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store8(vm, 0, l10, 1u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 2i32;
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
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 1u32)?;
                    l15 = s_i32_0;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
            l16 = s_i32_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l16, l4, host)?;
            l17 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_5;
                    }
                    l18 = l17;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l19 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l16, l18, host)?;
                            l20 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                            ops::i64_store(vm, 0, l21, 8u32, l20)?;
                            s_i32_0 = l21;
                        } else {
                            l22 = 0i32;
                            l23 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = l24;
                        }
                    }
                    l25 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l25, 8u32)?;
                            l26 = s_i64_0;
                            s_i64_0 = l26;
                        } else {
                            break 'blk_5;
                        }
                    }
                    l27 = s_i64_0;
                    l17 = ops::i64_add(l17, 1i64);
                    l28 = l2;
                    l29 = l27;
                    s_i32_1 = ops::i32_load(vm, 0, l28, 4u32)?;
                    'blk_9: {
                        if ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l30 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l28, l29, host)?;
                            l31 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store8(vm, 0, l32, 0u32, l30)?;
                            ops::i32_store(vm, 0, l32, 4u32, l31)?;
                            s_i32_0 = l32;
                        } else {
                            l33 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                            l35 = l34;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                            ops::i32_store(vm, 0, l36, 4u32, l35)?;
                            s_i32_0 = l36;
                        }
                    }
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                            l38 = s_i32_0;
                            l39 = l38;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                            l41 = s_i32_0;
                            l42 = 0i32;
                            'blk_11: {
                                'blk_12: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l42, l41) != 0 {
                                        break 'blk_11;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 8i32)), 0u32)?;
                                    l43 = s_i64_0;
                                    'blk_13: {
                                        l44 = l43;
                                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                        'blk_14: {
                                            if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l45 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l5, l44, host)?;
                                                l46 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l47 = s_i32_0;
                                                ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                                                ops::i32_store8(vm, 0, l47, 1u32, l46)?;
                                                s_i32_0 = l47;
                                            } else {
                                                l48 = 0i32;
                                                l49 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l50 = s_i32_0;
                                                ops::i32_store8(vm, 0, l50, 0u32, l48)?;
                                                ops::i32_store8(vm, 0, l50, 1u32, l49)?;
                                                s_i32_0 = l50;
                                            }
                                        }
                                        l51 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                                        'blk_15: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l51, 1u32)?;
                                                l52 = s_i32_0;
                                                s_i32_0 = l52;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l53 = s_i32_0;
                                        'blk_16: {
                                            if ops::i32_eqz(l53) != 0 {
                                                l54 = l43;
                                                l55 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                                'blk_17: {
                                                    if ops::i64_lt_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l54, l55, host)?;
                                                        l56 = 1i32;
                                                        l57 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                        l58 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l58, 0u32, l56)?;
                                                        ops::i32_store8(vm, 0, l58, 1u32, l57)?;
                                                        s_i32_0 = l58;
                                                    } else {
                                                        l59 = 0i32;
                                                        l60 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                        l61 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l61, 0u32, l59)?;
                                                        ops::i32_store8(vm, 0, l61, 1u32, l60)?;
                                                        s_i32_0 = l61;
                                                    }
                                                }
                                                l62 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                                                'blk_18: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l62, 1u32)?;
                                                        l63 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l16, l43, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l42 = ops::i32_add(l42, 1i32);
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l64 = s_i32_0;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_d0618fd14acc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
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
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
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
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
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
    let mut l254: i64 = 0i64;
    let mut l255: i32 = 0i32;
    let mut l256: i64 = 0i64;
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
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, 0i32, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l1, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l1)) != 0 {
                break 'blk_1;
            }
            l6 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l7 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                    ops::i32_store8(vm, 0, l9, 1u32, l8)?;
                    s_i32_0 = l9;
                } else {
                    l10 = 0i32;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store8(vm, 0, l12, 1u32, l11)?;
                    s_i32_0 = l12;
                }
            }
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 1u32)?;
                    l14 = s_i32_0;
                    s_i32_0 = l14;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l15 = s_i32_0;
            'blk_5: {
                if l15 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l16 = l2;
            l17 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                } else {
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
            l29 = s_i32_0;
            l30 = l5;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l30, l1)) != 0 {
                        break 'blk_8;
                    }
                    l31 = l30;
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_10: {
                        if ops::i64_lt_u(l31, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l32 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l31, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store8(vm, 0, l34, 0u32, l32)?;
                            ops::i32_store8(vm, 0, l34, 1u32, l33)?;
                            s_i32_0 = l34;
                        } else {
                            l35 = 0i32;
                            l36 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                            ops::i32_store8(vm, 0, l37, 1u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 1u32)?;
                            l39 = s_i32_0;
                            s_i32_0 = l39;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l40 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l40) != 0 {
                            l41 = l28;
                            l42 = l30;
                            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l43 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l41, l42, host)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store8(vm, 0, l45, 0u32, l43)?;
                                    ops::i32_store8(vm, 0, l45, 1u32, l44)?;
                                    s_i32_0 = l45;
                                } else {
                                    l46 = 0i32;
                                    l47 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store8(vm, 0, l48, 0u32, l46)?;
                                    ops::i32_store8(vm, 0, l48, 1u32, l47)?;
                                    s_i32_0 = l48;
                                }
                            }
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 1u32)?;
                                    l50 = s_i32_0;
                                    s_i32_0 = l50;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l51 = s_i32_0;
                            l52 = l2;
                            l53 = l30;
                            s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                            'blk_15: {
                                if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l54 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l52, l53, host)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                    s_i32_0 = l56;
                                } else {
                                    l57 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                    l59 = l58;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l60 = s_i32_0;
                                    ops::i32_store8(vm, 0, l60, 0u32, l57)?;
                                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                                    s_i32_0 = l60;
                                }
                            }
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    l62 = s_i32_0;
                                    s_i32_0 = l62;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    s_i32_0 = l63;
                                }
                            }
                            l64 = s_i32_0;
                            l65 = l64;
                            l66 = l5;
                            s_i32_1 = ops::i32_load(vm, 0, l65, 4u32)?;
                            'blk_17: {
                                if ops::i64_lt_u(l66, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l67 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l65, l66, host)?;
                                    l68 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                    ops::i32_store8(vm, 0, l69, 1u32, l68)?;
                                    s_i32_0 = l69;
                                } else {
                                    l70 = 0i32;
                                    l71 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store8(vm, 0, l72, 0u32, l70)?;
                                    ops::i32_store8(vm, 0, l72, 1u32, l71)?;
                                    s_i32_0 = l72;
                                }
                            }
                            l73 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 1u32)?;
                                    l74 = s_i32_0;
                                    s_i32_0 = l74;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l75 = s_i32_0;
                            'blk_19: {
                                if l51 != 0 {
                                    s_i32_0 = l75;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l76 = l30;
                                    l77 = 1i32;
                                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                    'blk_21: {
                                        if ops::i64_lt_u(l76, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l3, l76, l77, host)?;
                                            l78 = 1i32;
                                            l79 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                            l80 = s_i32_0;
                                            ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                                            ops::i32_store8(vm, 0, l80, 1u32, l79)?;
                                            s_i32_0 = l80;
                                        } else {
                                            l81 = 0i32;
                                            l82 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                            l83 = s_i32_0;
                                            ops::i32_store8(vm, 0, l83, 0u32, l81)?;
                                            ops::i32_store8(vm, 0, l83, 1u32, l82)?;
                                            s_i32_0 = l83;
                                        }
                                    }
                                    l84 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 1u32)?;
                                            l85 = s_i32_0;
                                        }
                                    }
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l29, l30, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l30 = ops::i64_add(l30, 1i64);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l29, host)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
            'blk_23: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    l87 = l0;
                    l88 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l87, 4u32)?;
                    'blk_24: {
                        if ops::i64_lt_u(l88, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l89 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l87, l88, host)?;
                            l90 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l91 = s_i32_0;
                            ops::i32_store8(vm, 0, l91, 0u32, l89)?;
                            ops::i32_store(vm, 0, l91, 4u32, l90)?;
                            s_i32_0 = l91;
                        } else {
                            l92 = 0i32;
                            l93 = 0i32;
                            l94 = 0i32;
                            l95 = 0i32;
                            l96 = 0i32;
                            l97 = 0i32;
                            l98 = 0i32;
                            l99 = 0i64;
                            l100 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l101 = s_i32_0;
                            ops::i64_store(vm, 0, l101, 0u32, l99)?;
                            ops::i64_store(vm, 0, l101, 8u32, l100)?;
                            l102 = l101;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                            l104 = l103;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            l106 = l105;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                            l108 = l107;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                            l110 = l109;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l112 = l111;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                            l114 = l113;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l115 = s_i32_0;
                            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                            l116 = l115;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                            l118 = l117;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store8(vm, 0, l119, 0u32, l93)?;
                            ops::i32_store8(vm, 0, l119, 1u32, l94)?;
                            ops::i32_store8(vm, 0, l119, 2u32, l95)?;
                            ops::i32_store8(vm, 0, l119, 3u32, l96)?;
                            ops::i32_store8(vm, 0, l119, 4u32, l97)?;
                            ops::i32_store8(vm, 0, l119, 5u32, l98)?;
                            ops::i32_store(vm, 0, l119, 8u32, l102)?;
                            ops::i32_store(vm, 0, l119, 12u32, l104)?;
                            ops::i32_store(vm, 0, l119, 16u32, l106)?;
                            ops::i32_store(vm, 0, l119, 20u32, l108)?;
                            ops::i32_store(vm, 0, l119, 24u32, l110)?;
                            ops::i32_store(vm, 0, l119, 28u32, l112)?;
                            ops::i32_store(vm, 0, l119, 32u32, l114)?;
                            ops::i32_store(vm, 0, l119, 36u32, l116)?;
                            ops::i32_store(vm, 0, l119, 40u32, l118)?;
                            l120 = l119;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store8(vm, 0, l121, 0u32, l92)?;
                            ops::i32_store(vm, 0, l121, 4u32, l120)?;
                            s_i32_0 = l121;
                        }
                    }
                    l122 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                            l123 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l123, host)?;
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                    l124 = l125;
                    l126 = -1i64;
                    l127 = -1i64;
                    l128 = l86;
                    s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                    l129 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l128, 4u32)?;
                    l130 = s_i32_0;
                    l131 = 0i32;
                    'blk_26: {
                        'blk_27: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l131, l130) != 0 {
                                break 'blk_26;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l129, ops::i32_mul(l131, 8i32)), 0u32)?;
                            l132 = s_i64_0;
                            'blk_28: {
                                l133 = l0;
                                l134 = l132;
                                s_i32_1 = ops::i32_load(vm, 0, l133, 4u32)?;
                                'blk_29: {
                                    if ops::i64_lt_u(l134, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l135 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l133, l134, host)?;
                                        l136 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l137 = s_i32_0;
                                        ops::i32_store8(vm, 0, l137, 0u32, l135)?;
                                        ops::i32_store(vm, 0, l137, 4u32, l136)?;
                                        s_i32_0 = l137;
                                    } else {
                                        l138 = 0i32;
                                        l139 = 0i32;
                                        l140 = 0i32;
                                        l141 = 0i32;
                                        l142 = 0i32;
                                        l143 = 0i32;
                                        l144 = 0i32;
                                        l145 = 0i64;
                                        l146 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l147 = s_i32_0;
                                        ops::i64_store(vm, 0, l147, 0u32, l145)?;
                                        ops::i64_store(vm, 0, l147, 8u32, l146)?;
                                        l148 = l147;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l149 = s_i32_0;
                                        ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                                        ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                                        l150 = l149;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l151 = s_i32_0;
                                        ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                                        ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                                        l152 = l151;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l153 = s_i32_0;
                                        ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                                        ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                                        l154 = l153;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l155 = s_i32_0;
                                        ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                                        ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                                        l156 = l155;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l157 = s_i32_0;
                                        ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                                        ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                                        l158 = l157;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l159 = s_i32_0;
                                        ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                                        ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                                        l160 = l159;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l161 = s_i32_0;
                                        ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                                        ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                                        l162 = l161;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l163 = s_i32_0;
                                        ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                                        ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                                        l164 = l163;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                        l165 = s_i32_0;
                                        ops::i32_store8(vm, 0, l165, 0u32, l139)?;
                                        ops::i32_store8(vm, 0, l165, 1u32, l140)?;
                                        ops::i32_store8(vm, 0, l165, 2u32, l141)?;
                                        ops::i32_store8(vm, 0, l165, 3u32, l142)?;
                                        ops::i32_store8(vm, 0, l165, 4u32, l143)?;
                                        ops::i32_store8(vm, 0, l165, 5u32, l144)?;
                                        ops::i32_store(vm, 0, l165, 8u32, l148)?;
                                        ops::i32_store(vm, 0, l165, 12u32, l150)?;
                                        ops::i32_store(vm, 0, l165, 16u32, l152)?;
                                        ops::i32_store(vm, 0, l165, 20u32, l154)?;
                                        ops::i32_store(vm, 0, l165, 24u32, l156)?;
                                        ops::i32_store(vm, 0, l165, 28u32, l158)?;
                                        ops::i32_store(vm, 0, l165, 32u32, l160)?;
                                        ops::i32_store(vm, 0, l165, 36u32, l162)?;
                                        ops::i32_store(vm, 0, l165, 40u32, l164)?;
                                        l166 = l165;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l167 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l167, 0u32, l138)?;
                                        ops::i32_store(vm, 0, l167, 4u32, l166)?;
                                        s_i32_0 = l167;
                                    }
                                }
                                l168 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l168, 0u32)?;
                                'blk_30: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l168, 4u32)?;
                                        l169 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l169, 4u32)?;
                                        'blk_31: {
                                            if s_i32_0 != 0 {
                                                s_i32_1 = ops::i32_load(vm, 0, l169, 12u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l124, s_i32_1, host)?;
                                                l124 = s_i32_0;
                                                'blk_32: {
                                                    if ops::i64_eq(l126, -1i64) != 0 {
                                                        l126 = l132;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l169, 5u32)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i64_eq(l127, -1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                l127 = l132;
                                            } else {
                                            }
                                        }
                                    } else {
                                    }
                                }
                            }
                            l131 = ops::i32_add(l131, 1i32);
                            continue 'blk_27;
                            break 'blk_27;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
                    'blk_35: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            l170 = l86;
                            s_i32_0 = ops::i32_load(vm, 0, l170, 0u32)?;
                            l171 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l170, 4u32)?;
                            l172 = s_i32_0;
                            l173 = 0i32;
                            'blk_36: {
                                'blk_37: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l173, l172) != 0 {
                                        break 'blk_36;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l171, ops::i32_mul(l173, 8i32)), 0u32)?;
                                    l174 = s_i64_0;
                                    'blk_38: {
                                        l175 = l0;
                                        l176 = l174;
                                        s_i32_1 = ops::i32_load(vm, 0, l175, 4u32)?;
                                        'blk_39: {
                                            if ops::i64_lt_u(l176, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l177 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l175, l176, host)?;
                                                l178 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                l179 = s_i32_0;
                                                ops::i32_store8(vm, 0, l179, 0u32, l177)?;
                                                ops::i32_store(vm, 0, l179, 4u32, l178)?;
                                                s_i32_0 = l179;
                                            } else {
                                                l180 = 0i32;
                                                l181 = 0i32;
                                                l182 = 0i32;
                                                l183 = 0i32;
                                                l184 = 0i32;
                                                l185 = 0i32;
                                                l186 = 0i32;
                                                l187 = 0i64;
                                                l188 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l189 = s_i32_0;
                                                ops::i64_store(vm, 0, l189, 0u32, l187)?;
                                                ops::i64_store(vm, 0, l189, 8u32, l188)?;
                                                l190 = l189;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l191 = s_i32_0;
                                                ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                                ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                                l192 = l191;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l193 = s_i32_0;
                                                ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                                                ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                                                l194 = l193;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l195 = s_i32_0;
                                                ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                                                ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                                                l196 = l195;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l197 = s_i32_0;
                                                ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                                                ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                                                l198 = l197;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l199 = s_i32_0;
                                                ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                                                ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                                                l200 = l199;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l201 = s_i32_0;
                                                ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
                                                ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
                                                l202 = l201;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l203 = s_i32_0;
                                                ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                                                ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                                                l204 = l203;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l205 = s_i32_0;
                                                ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                                                ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                                                l206 = l205;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                l207 = s_i32_0;
                                                ops::i32_store8(vm, 0, l207, 0u32, l181)?;
                                                ops::i32_store8(vm, 0, l207, 1u32, l182)?;
                                                ops::i32_store8(vm, 0, l207, 2u32, l183)?;
                                                ops::i32_store8(vm, 0, l207, 3u32, l184)?;
                                                ops::i32_store8(vm, 0, l207, 4u32, l185)?;
                                                ops::i32_store8(vm, 0, l207, 5u32, l186)?;
                                                ops::i32_store(vm, 0, l207, 8u32, l190)?;
                                                ops::i32_store(vm, 0, l207, 12u32, l192)?;
                                                ops::i32_store(vm, 0, l207, 16u32, l194)?;
                                                ops::i32_store(vm, 0, l207, 20u32, l196)?;
                                                ops::i32_store(vm, 0, l207, 24u32, l198)?;
                                                ops::i32_store(vm, 0, l207, 28u32, l200)?;
                                                ops::i32_store(vm, 0, l207, 32u32, l202)?;
                                                ops::i32_store(vm, 0, l207, 36u32, l204)?;
                                                ops::i32_store(vm, 0, l207, 40u32, l206)?;
                                                l208 = l207;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                l209 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l209, 0u32, l180)?;
                                                ops::i32_store(vm, 0, l209, 4u32, l208)?;
                                                s_i32_0 = l209;
                                            }
                                        }
                                        l210 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l210, 0u32)?;
                                        'blk_40: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l210, 4u32)?;
                                                l211 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l211, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l173 = ops::i32_add(l173, 1i32);
                                    continue 'blk_37;
                                    break 'blk_37;
                                }
                            }
                        } else {
                            'blk_41: {
                                if ops::i64_eq(l126, -1i64) != 0 {
                                    'blk_42: {
                                        if ops::i64_ne(l127, -1i64) != 0 {
                                            s_i64_0 = l127;
                                        } else {
                                            s_i64_0 = l5;
                                        }
                                    }
                                    l126 = s_i64_0;
                                } else {
                                }
                            }
                            l212 = l0;
                            l213 = l126;
                            s_i32_1 = ops::i32_load(vm, 0, l212, 4u32)?;
                            'blk_43: {
                                if ops::i64_lt_u(l213, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l214 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l212, l213, host)?;
                                    l215 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l216 = s_i32_0;
                                    ops::i32_store8(vm, 0, l216, 0u32, l214)?;
                                    ops::i32_store(vm, 0, l216, 4u32, l215)?;
                                    s_i32_0 = l216;
                                } else {
                                    l217 = 0i32;
                                    l218 = 0i32;
                                    l219 = 0i32;
                                    l220 = 0i32;
                                    l221 = 0i32;
                                    l222 = 0i32;
                                    l223 = 0i32;
                                    l224 = 0i64;
                                    l225 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l226 = s_i32_0;
                                    ops::i64_store(vm, 0, l226, 0u32, l224)?;
                                    ops::i64_store(vm, 0, l226, 8u32, l225)?;
                                    l227 = l226;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l228 = s_i32_0;
                                    ops::i32_store(vm, 0, l228, 0u32, ops::i32_add(l228, 16i32))?;
                                    ops::i32_store(vm, 0, l228, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l228, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l228, 12u32, 1i32)?;
                                    l229 = l228;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l230 = s_i32_0;
                                    ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                                    ops::i32_store(vm, 0, l230, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l230, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                                    l231 = l230;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l232 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
                                    ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
                                    l233 = l232;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l234 = s_i32_0;
                                    ops::i32_store(vm, 0, l234, 0u32, ops::i32_add(l234, 16i32))?;
                                    ops::i32_store(vm, 0, l234, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l234, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l234, 12u32, 1i32)?;
                                    l235 = l234;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l236 = s_i32_0;
                                    ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
                                    ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
                                    l237 = l236;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l238 = s_i32_0;
                                    ops::i32_store(vm, 0, l238, 0u32, ops::i32_add(l238, 16i32))?;
                                    ops::i32_store(vm, 0, l238, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l238, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l238, 12u32, 1i32)?;
                                    l239 = l238;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l240 = s_i32_0;
                                    ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                                    ops::i32_store(vm, 0, l240, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l240, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                                    l241 = l240;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l242 = s_i32_0;
                                    ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
                                    ops::i32_store(vm, 0, l242, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l242, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
                                    l243 = l242;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                    l244 = s_i32_0;
                                    ops::i32_store8(vm, 0, l244, 0u32, l218)?;
                                    ops::i32_store8(vm, 0, l244, 1u32, l219)?;
                                    ops::i32_store8(vm, 0, l244, 2u32, l220)?;
                                    ops::i32_store8(vm, 0, l244, 3u32, l221)?;
                                    ops::i32_store8(vm, 0, l244, 4u32, l222)?;
                                    ops::i32_store8(vm, 0, l244, 5u32, l223)?;
                                    ops::i32_store(vm, 0, l244, 8u32, l227)?;
                                    ops::i32_store(vm, 0, l244, 12u32, l229)?;
                                    ops::i32_store(vm, 0, l244, 16u32, l231)?;
                                    ops::i32_store(vm, 0, l244, 20u32, l233)?;
                                    ops::i32_store(vm, 0, l244, 24u32, l235)?;
                                    ops::i32_store(vm, 0, l244, 28u32, l237)?;
                                    ops::i32_store(vm, 0, l244, 32u32, l239)?;
                                    ops::i32_store(vm, 0, l244, 36u32, l241)?;
                                    ops::i32_store(vm, 0, l244, 40u32, l243)?;
                                    l245 = l244;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l246 = s_i32_0;
                                    ops::i32_store8(vm, 0, l246, 0u32, l217)?;
                                    ops::i32_store(vm, 0, l246, 4u32, l245)?;
                                    s_i32_0 = l246;
                                }
                            }
                            l247 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l247, 0u32)?;
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l247, 4u32)?;
                                    l248 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l249 = s_i32_0;
                                    l250 = l86;
                                    s_i32_0 = ops::i32_load(vm, 0, l250, 0u32)?;
                                    l251 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l250, 4u32)?;
                                    l252 = s_i32_0;
                                    l253 = 0i32;
                                    'blk_45: {
                                        'blk_46: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l253, l252) != 0 {
                                                break 'blk_45;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l251, ops::i32_mul(l253, 8i32)), 0u32)?;
                                            l254 = s_i64_0;
                                            'blk_47: {
                                                'blk_48: {
                                                    if ops::i64_ne(l254, l126) != 0 {
                                                        l255 = l0;
                                                        l256 = l254;
                                                        s_i32_1 = ops::i32_load(vm, 0, l255, 4u32)?;
                                                        'blk_49: {
                                                            if ops::i64_lt_u(l256, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l257 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l255, l256, host)?;
                                                                l258 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l259 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l259, 0u32, l257)?;
                                                                ops::i32_store(vm, 0, l259, 4u32, l258)?;
                                                                s_i32_0 = l259;
                                                            } else {
                                                                l260 = 0i32;
                                                                l261 = 0i32;
                                                                l262 = 0i32;
                                                                l263 = 0i32;
                                                                l264 = 0i32;
                                                                l265 = 0i32;
                                                                l266 = 0i32;
                                                                l267 = 0i64;
                                                                l268 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l269 = s_i32_0;
                                                                ops::i64_store(vm, 0, l269, 0u32, l267)?;
                                                                ops::i64_store(vm, 0, l269, 8u32, l268)?;
                                                                l270 = l269;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l271 = s_i32_0;
                                                                ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                                                                ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                                                                l272 = l271;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l273 = s_i32_0;
                                                                ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                                                                ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                                                                l274 = l273;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l275 = s_i32_0;
                                                                ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
                                                                ops::i32_store(vm, 0, l275, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l275, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
                                                                l276 = l275;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l277 = s_i32_0;
                                                                ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
                                                                ops::i32_store(vm, 0, l277, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l277, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
                                                                l278 = l277;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l279 = s_i32_0;
                                                                ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
                                                                ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
                                                                l280 = l279;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l281 = s_i32_0;
                                                                ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
                                                                ops::i32_store(vm, 0, l281, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l281, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
                                                                l282 = l281;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l283 = s_i32_0;
                                                                ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
                                                                ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
                                                                l284 = l283;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l285 = s_i32_0;
                                                                ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
                                                                ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
                                                                l286 = l285;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                                l287 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l287, 0u32, l261)?;
                                                                ops::i32_store8(vm, 0, l287, 1u32, l262)?;
                                                                ops::i32_store8(vm, 0, l287, 2u32, l263)?;
                                                                ops::i32_store8(vm, 0, l287, 3u32, l264)?;
                                                                ops::i32_store8(vm, 0, l287, 4u32, l265)?;
                                                                ops::i32_store8(vm, 0, l287, 5u32, l266)?;
                                                                ops::i32_store(vm, 0, l287, 8u32, l270)?;
                                                                ops::i32_store(vm, 0, l287, 12u32, l272)?;
                                                                ops::i32_store(vm, 0, l287, 16u32, l274)?;
                                                                ops::i32_store(vm, 0, l287, 20u32, l276)?;
                                                                ops::i32_store(vm, 0, l287, 24u32, l278)?;
                                                                ops::i32_store(vm, 0, l287, 28u32, l280)?;
                                                                ops::i32_store(vm, 0, l287, 32u32, l282)?;
                                                                ops::i32_store(vm, 0, l287, 36u32, l284)?;
                                                                ops::i32_store(vm, 0, l287, 40u32, l286)?;
                                                                vm.deduct_1(host)?;
                                                                l288 = l287;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l289 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l289, 0u32, l260)?;
                                                                ops::i32_store(vm, 0, l289, 4u32, l288)?;
                                                                s_i32_0 = l289;
                                                            }
                                                        }
                                                        l290 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l290, 0u32)?;
                                                        'blk_50: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l290, 4u32)?;
                                                                l291 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l249, l291, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                            }
                                            l253 = ops::i32_add(l253, 1i32);
                                            continue 'blk_46;
                                            break 'blk_46;
                                        }
                                    }
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l249, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l248, s_i32_2, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, s_i32_1, host)?;
                                } else {
                                }
                            }
                        }
                    }
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l4, host)?;
    l292 = s_i32_0;
    return Ok(l292);
    }

    #[inline(never)]
    pub fn f_053205d29a06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l4 = s_i32_0;
            l5 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l7) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 4i32)), 0u32)?;
                    l9 = s_i32_0;
                    'blk_4: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l9, host)?;
                        l4 = s_i32_0;
                    }
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
                    l14 = s_i32_0;
                    'blk_7: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l14, host)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l14, host)?;
                                l2 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l15 = l2;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_11: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l20, host)?;
                'blk_12: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l20, host)?;
                        l2 = s_i32_0;
                    } else {
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l21 = l2;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_808a68e84229(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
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
    let mut l124: i64 = 0i64;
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
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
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
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l3, host)?;
                l3 = s_i32_0;
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = l1;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l3, host)?;
                l3 = s_i32_0;
            }
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l14 = s_i32_0;
    l15 = l1;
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
                s_i32_0 = ops::i32_load(vm, 0, l19, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l19, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l19, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l3, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l19, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, s_i32_2, l20, l21, host)?;
                l22 = s_i32_0;
                l23 = l19;
                l24 = l20;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l25 = s_i32_1;
                vm.memory_copy(0, 0, l25, l23, 44i32, host)?;
                ops::i32_store(vm, 0, l25, 24u32, l24)?;
                l26 = l25;
                l27 = l22;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l28 = s_i32_1;
                vm.memory_copy(0, 0, l28, l26, 44i32, host)?;
                ops::i32_store(vm, 0, l28, 40u32, l27)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l14, l28, host)?;
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l14, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l30 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l29, host)?;
    l31 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, 0i32, l30, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l33 = s_i32_0;
    l34 = 0i64;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l34, l30)) != 0 {
                break 'blk_10;
            }
            l35 = -1i64;
            l36 = 0i64;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l36, l30)) != 0 {
                        break 'blk_12;
                    }
                    l37 = l36;
                    s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l38 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l32, l37, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                            ops::i32_store8(vm, 0, l40, 1u32, l39)?;
                            s_i32_0 = l40;
                        } else {
                            l41 = 0i32;
                            l42 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store8(vm, 0, l43, 0u32, l41)?;
                            ops::i32_store8(vm, 0, l43, 1u32, l42)?;
                            s_i32_0 = l43;
                        }
                    }
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 1u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = l45;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l46 = s_i32_0;
                    'blk_16: {
                        if ops::i32_eqz(l46) != 0 {
                            l47 = 1i32;
                            l48 = l31;
                            l49 = l36;
                            s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                            'blk_17: {
                                if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l50 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l48, l49, host)?;
                                    l51 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                                    s_i32_0 = l52;
                                } else {
                                    l53 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                    l55 = l54;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                    s_i32_0 = l56;
                                }
                            }
                            l57 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                    l58 = s_i32_0;
                                    l59 = l58;
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                    l61 = s_i32_0;
                                    l62 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l62, l61) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 8i32)), 0u32)?;
                                            l63 = s_i64_0;
                                            'blk_21: {
                                                l64 = l63;
                                                s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
                                                'blk_22: {
                                                    if ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l65 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l32, l64, host)?;
                                                        l66 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l67 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l67, 0u32, l65)?;
                                                        ops::i32_store8(vm, 0, l67, 1u32, l66)?;
                                                        s_i32_0 = l67;
                                                    } else {
                                                        l68 = 0i32;
                                                        l69 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l70 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                                        ops::i32_store8(vm, 0, l70, 1u32, l69)?;
                                                        s_i32_0 = l70;
                                                    }
                                                }
                                                l71 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                                                'blk_23: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l71, 1u32)?;
                                                        l72 = s_i32_0;
                                                        s_i32_0 = l72;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l73 = s_i32_0;
                                                'blk_24: {
                                                    if ops::i32_eqz(l73) != 0 {
                                                        l47 = 0i32;
                                                        break 'blk_19;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l62 = ops::i32_add(l62, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_25: {
                                if l47 != 0 {
                                    l35 = l36;
                                    break 'blk_12;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l36 = ops::i64_add(l36, 1i64);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            'blk_26: {
                if ops::i64_eq(l35, -1i64) != 0 {
                    l74 = 0i64;
                    'blk_27: {
                        'blk_28: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l74, l30)) != 0 {
                                break 'blk_27;
                            }
                            l75 = l74;
                            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
                            'blk_29: {
                                if ops::i64_lt_u(l75, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l76 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l32, l75, host)?;
                                    l77 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                                    ops::i32_store8(vm, 0, l78, 1u32, l77)?;
                                    s_i32_0 = l78;
                                } else {
                                    l79 = 0i32;
                                    l80 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l81 = s_i32_0;
                                    ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                                    ops::i32_store8(vm, 0, l81, 1u32, l80)?;
                                    s_i32_0 = l81;
                                }
                            }
                            l82 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 1u32)?;
                                    l83 = s_i32_0;
                                    s_i32_0 = l83;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l84 = s_i32_0;
                            l85 = l29;
                            l86 = l74;
                            s_i32_1 = ops::i32_load(vm, 0, l85, 4u32)?;
                            'blk_31: {
                                if ops::i64_lt_u(l86, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l87 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l85, l86, host)?;
                                    l88 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store8(vm, 0, l89, 0u32, l87)?;
                                    ops::i32_store(vm, 0, l89, 4u32, l88)?;
                                    s_i32_0 = l89;
                                } else {
                                    l90 = 0i32;
                                    l91 = 0i32;
                                    l92 = 0i32;
                                    l93 = 0i32;
                                    l94 = 0i32;
                                    l95 = 0i32;
                                    l96 = 0i32;
                                    l97 = 0i64;
                                    l98 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i64_store(vm, 0, l99, 0u32, l97)?;
                                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                    l100 = l99;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                                    l102 = l101;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                    l104 = l103;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    l106 = l105;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    l108 = l107;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                    l110 = l109;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l111 = s_i32_0;
                                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                    l112 = l111;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                    l114 = l113;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store8(vm, 0, l117, 0u32, l91)?;
                                    ops::i32_store8(vm, 0, l117, 1u32, l92)?;
                                    ops::i32_store8(vm, 0, l117, 2u32, l93)?;
                                    ops::i32_store8(vm, 0, l117, 3u32, l94)?;
                                    ops::i32_store8(vm, 0, l117, 4u32, l95)?;
                                    ops::i32_store8(vm, 0, l117, 5u32, l96)?;
                                    ops::i32_store(vm, 0, l117, 8u32, l100)?;
                                    ops::i32_store(vm, 0, l117, 12u32, l102)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l117, 16u32, l104)?;
                                    ops::i32_store(vm, 0, l117, 20u32, l106)?;
                                    ops::i32_store(vm, 0, l117, 24u32, l108)?;
                                    ops::i32_store(vm, 0, l117, 28u32, l110)?;
                                    ops::i32_store(vm, 0, l117, 32u32, l112)?;
                                    ops::i32_store(vm, 0, l117, 36u32, l114)?;
                                    ops::i32_store(vm, 0, l117, 40u32, l116)?;
                                    l118 = l117;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l119 = s_i32_0;
                                    ops::i32_store8(vm, 0, l119, 0u32, l90)?;
                                    ops::i32_store(vm, 0, l119, 4u32, l118)?;
                                    s_i32_0 = l119;
                                }
                            }
                            l120 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                                    l121 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l122 = s_i32_0;
                            'blk_33: {
                                if ops::i32_eqz(l84) != 0 {
                                    s_i32_0 = l122;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l35 = l74;
                                    break 'blk_27;
                                } else {
                                }
                            }
                            l74 = ops::i64_add(l74, 1i64);
                            continue 'blk_28;
                            break 'blk_28;
                        }
                    }
                } else {
                }
            }
            'blk_35: {
                if ops::i64_eq(l35, -1i64) != 0 {
                    l123 = 0i64;
                    'blk_36: {
                        'blk_37: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l123, l30)) != 0 {
                                break 'blk_36;
                            }
                            l124 = l123;
                            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
                            'blk_38: {
                                if ops::i64_lt_u(l124, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l125 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l32, l124, host)?;
                                    l126 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l127 = s_i32_0;
                                    ops::i32_store8(vm, 0, l127, 0u32, l125)?;
                                    ops::i32_store8(vm, 0, l127, 1u32, l126)?;
                                    s_i32_0 = l127;
                                } else {
                                    l128 = 0i32;
                                    l129 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l130 = s_i32_0;
                                    ops::i32_store8(vm, 0, l130, 0u32, l128)?;
                                    ops::i32_store8(vm, 0, l130, 1u32, l129)?;
                                    s_i32_0 = l130;
                                }
                            }
                            l131 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l131, 0u32)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 1u32)?;
                                    l132 = s_i32_0;
                                    s_i32_0 = l132;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l133 = s_i32_0;
                            'blk_40: {
                                if ops::i32_eqz(l133) != 0 {
                                    l35 = l123;
                                    break 'blk_36;
                                } else {
                                }
                            }
                            l123 = ops::i64_add(l123, 1i64);
                            continue 'blk_37;
                            break 'blk_37;
                        }
                    }
                } else {
                }
            }
            'blk_41: {
                if ops::i64_eq(l35, -1i64) != 0 {
                    break 'blk_10;
                } else {
                }
            }
            l134 = l35;
            l135 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
            'blk_42: {
                if ops::i64_lt_u(l134, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l32, l134, l135, host)?;
                    l136 = 1i32;
                    l137 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store8(vm, 0, l138, 0u32, l136)?;
                    ops::i32_store8(vm, 0, l138, 1u32, l137)?;
                    s_i32_0 = l138;
                } else {
                    l139 = 0i32;
                    l140 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l141 = s_i32_0;
                    ops::i32_store8(vm, 0, l141, 0u32, l139)?;
                    ops::i32_store8(vm, 0, l141, 1u32, l140)?;
                    s_i32_0 = l141;
                }
            }
            l142 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
            'blk_43: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l142, 1u32)?;
                    l143 = s_i32_0;
                }
            }
            l144 = l29;
            l145 = l35;
            s_i32_1 = ops::i32_load(vm, 0, l144, 4u32)?;
            'blk_44: {
                if ops::i64_lt_u(l145, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l146 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l144, l145, host)?;
                    l147 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l148 = s_i32_0;
                    ops::i32_store8(vm, 0, l148, 0u32, l146)?;
                    ops::i32_store(vm, 0, l148, 4u32, l147)?;
                    s_i32_0 = l148;
                } else {
                    l149 = 0i32;
                    l150 = 0i32;
                    l151 = 0i32;
                    l152 = 0i32;
                    l153 = 0i32;
                    l154 = 0i32;
                    l155 = 0i32;
                    l156 = 0i64;
                    l157 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l158 = s_i32_0;
                    ops::i64_store(vm, 0, l158, 0u32, l156)?;
                    ops::i64_store(vm, 0, l158, 8u32, l157)?;
                    l159 = l158;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                    ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                    l161 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l162 = s_i32_0;
                    ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                    ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                    l163 = l162;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    l165 = l164;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                    ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                    l167 = l166;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                    ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                    l171 = l170;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    l173 = l172;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l174 = s_i32_0;
                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                    l175 = l174;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store8(vm, 0, l176, 0u32, l150)?;
                    ops::i32_store8(vm, 0, l176, 1u32, l151)?;
                    ops::i32_store8(vm, 0, l176, 2u32, l152)?;
                    ops::i32_store8(vm, 0, l176, 3u32, l153)?;
                    ops::i32_store8(vm, 0, l176, 4u32, l154)?;
                    ops::i32_store8(vm, 0, l176, 5u32, l155)?;
                    ops::i32_store(vm, 0, l176, 8u32, l159)?;
                    ops::i32_store(vm, 0, l176, 12u32, l161)?;
                    ops::i32_store(vm, 0, l176, 16u32, l163)?;
                    ops::i32_store(vm, 0, l176, 20u32, l165)?;
                    ops::i32_store(vm, 0, l176, 24u32, l167)?;
                    ops::i32_store(vm, 0, l176, 28u32, l169)?;
                    ops::i32_store(vm, 0, l176, 32u32, l171)?;
                    ops::i32_store(vm, 0, l176, 36u32, l173)?;
                    ops::i32_store(vm, 0, l176, 40u32, l175)?;
                    l177 = l176;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store8(vm, 0, l178, 0u32, l149)?;
                    ops::i32_store(vm, 0, l178, 4u32, l177)?;
                    s_i32_0 = l178;
                }
            }
            l179 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
            'blk_45: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l179, 4u32)?;
                    l180 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l180, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l33, s_i32_1, host)?;
                } else {
                }
            }
            l34 = ops::i64_add(l34, 1i64);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l33, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l33, host)?;
    l181 = s_i32_0;
    return Ok(l181);
    }

    #[inline(never)]
    pub fn f_291006025f05(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l6 = s_i64_0;
    'blk_1: {
        if l4 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l6, s_i32_2, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 262i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                            l9 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                            l6 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l10 = 1i64;
                                    l6 = ops::i64_add(l6, 1i64);
                                    'blk_6: {
                                        'blk_7: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            'blk_8: {
                                                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    s_i32_0 = ops::i64_gt_u(l10, 0i64);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_6;
                                            }
                                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l6, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            l11 = s_i32_0;
                                            'blk_9: {
                                                if ops::i32_eq(l11, 255i32) != 0 {
                                                    l6 = ops::i64_add(l6, 2i64);
                                                } else {
                                                    'blk_10: {
                                                        if ops::i32_eq(l11, 262i32) != 0 {
                                                            l10 = ops::i64_add(l10, 1i64);
                                                        } else {
                                                            'blk_11: {
                                                                if ops::i32_eq(l11, 263i32) != 0 {
                                                                    l10 = ops::i64_sub(l10, 1i64);
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                    }
                                                    l6 = ops::i64_add(l6, 1i64);
                                                }
                                            }
                                            continue 'blk_7;
                                            break 'blk_7;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l6, host)?;
                                    l6 = s_i64_0;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                                    l12 = s_i32_0;
                                    l13 = l0;
                                    l14 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l15 = s_i32_0;
                                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                                    l16 = l15;
                                    l17 = l2;
                                    l18 = l12;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store(vm, 0, l19, 0u32, l13)?;
                                    ops::i32_store8(vm, 0, l19, 4u32, l14)?;
                                    ops::i32_store(vm, 0, l19, 8u32, l16)?;
                                    ops::i64_store(vm, 0, l19, 16u32, l17)?;
                                    ops::i32_store(vm, 0, l19, 24u32, l18)?;
                                    l20 = l19;
                                    return Ok(l20);
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    'blk_12: {
                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
                            l6 = s_i64_0;
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l6, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    'blk_13: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l22 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                    l24 = s_i32_0;
                    l25 = l0;
                    l26 = 1i32;
                    l27 = l24;
                    s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                    l28 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l25)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l26)?;
                    ops::i32_store(vm, 0, l31, 8u32, l27)?;
                    ops::i64_store(vm, 0, l31, 16u32, l28)?;
                    ops::i32_store(vm, 0, l31, 24u32, l30)?;
                    s_i32_0 = l31;
                } else {
                    l32 = l0;
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    l36 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 59i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 43i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 43i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 2334111957543710293i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 7594873770396181609i64)?;
                    ops::i64_store(vm, 0, l37, 32u32, 8243107278864020069i64)?;
                    ops::i64_store(vm, 0, l37, 40u32, 2336920844512751205i64)?;
                    ops::i64_store(vm, 0, l37, 48u32, 7887319652481655620i64)?;
                    ops::i32_store8(vm, 0, l37, 56u32, 101i32)?;
                    ops::i32_store8(vm, 0, l37, 57u32, 110i32)?;
                    ops::i32_store8(vm, 0, l37, 58u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l37, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l32)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l33)?;
                    ops::i32_store(vm, 0, l39, 8u32, l35)?;
                    ops::i64_store(vm, 0, l39, 16u32, l36)?;
                    ops::i32_store(vm, 0, l39, 24u32, l38)?;
                    s_i32_0 = l39;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l40 = s_i32_0;
            l41 = l0;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            l45 = l2;
            l46 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l41)?;
            ops::i32_store8(vm, 0, l47, 4u32, l42)?;
            ops::i32_store(vm, 0, l47, 8u32, l44)?;
            ops::i64_store(vm, 0, l47, 16u32, l45)?;
            ops::i32_store(vm, 0, l47, 24u32, l46)?;
            s_i32_0 = l47;
        }
    }
    l48 = s_i32_0;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_78f4ffb165fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut l34: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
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
    let mut l82: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l7 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l7, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 310i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l6;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 61i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7954891196368708946i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 8295751938406113652i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 7599104626777945189i64)?;
            ops::i64_store(vm, 0, l13, 40u32, 7152877709699540338i64)?;
            ops::i64_store(vm, 0, l13, 48u32, 7152892884083094304i64)?;
            ops::i32_store8(vm, 0, l13, 56u32, 32i32)?;
            ops::i32_store8(vm, 0, l13, 57u32, 51i32)?;
            ops::i32_store8(vm, 0, l13, 58u32, 49i32)?;
            ops::i32_store8(vm, 0, l13, 59u32, 49i32)?;
            ops::i32_store8(vm, 0, l13, 60u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 8007502892198620251i64)?;
            ops::i32_store8(vm, 0, l14, 24u32, 112i32)?;
            ops::i32_store8(vm, 0, l14, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l14, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l14, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l14, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l14, 29u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l8)?;
            ops::i32_store8(vm, 0, l16, 4u32, l9)?;
            ops::i32_store(vm, 0, l16, 8u32, l11)?;
            ops::i64_store(vm, 0, l16, 16u32, l12)?;
            ops::i32_store(vm, 0, l16, 24u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l7, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l19 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l20 = l6;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    l24 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 54i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l25, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l25, 24u32, 6734134239452405860i64)?;
                    ops::i64_store(vm, 0, l25, 32u32, 8246202458560162080i64)?;
                    ops::i64_store(vm, 0, l25, 40u32, 7598805623977112421i64)?;
                    ops::i32_store8(vm, 0, l25, 48u32, 111i32)?;
                    ops::i32_store8(vm, 0, l25, 49u32, 110i32)?;
                    ops::i32_store8(vm, 0, l25, 50u32, 32i32)?;
                    ops::i32_store8(vm, 0, l25, 51u32, 115i32)?;
                    ops::i32_store8(vm, 0, l25, 52u32, 101i32)?;
                    ops::i32_store8(vm, 0, l25, 53u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l25, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, l20)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l27, 4u32, l21)?;
                    ops::i32_store(vm, 0, l27, 8u32, l23)?;
                    ops::i64_store(vm, 0, l27, 16u32, l24)?;
                    ops::i32_store(vm, 0, l27, 24u32, l26)?;
                    l28 = l27;
                    return Ok(l28);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l29 = s_i32_0;
                    l30 = l6;
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    l34 = l2;
                    l35 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l30)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l31)?;
                    ops::i32_store(vm, 0, l36, 8u32, l33)?;
                    ops::i64_store(vm, 0, l36, 16u32, l34)?;
                    ops::i32_store(vm, 0, l36, 24u32, l35)?;
                    l37 = l36;
                    return Ok(l37);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l38 = s_i64_0;
    l39 = ops::i64_sub(l38, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
    l40 = s_i64_0;
    'blk_5: {
        if ops::i64_lt_u(l40, l39) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l40, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 6i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            vm.deduct_1(host)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l42 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l40 = s_i64_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            l43 = l6;
                            l44 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            l46 = l45;
                            l47 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 59i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 43i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 43i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l48, 16u32, 7308623593077498189i64)?;
                            ops::i64_store(vm, 0, l48, 24u32, 7526754601088589924i64)?;
                            ops::i64_store(vm, 0, l48, 32u32, 8246202458560162080i64)?;
                            ops::i64_store(vm, 0, l48, 40u32, 7598805623977112421i64)?;
                            ops::i64_store(vm, 0, l48, 48u32, 7791355334422982255i64)?;
                            ops::i32_store8(vm, 0, l48, 56u32, 105i32)?;
                            ops::i32_store8(vm, 0, l48, 57u32, 115i32)?;
                            ops::i32_store8(vm, 0, l48, 58u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l48, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l43)?;
                            ops::i32_store8(vm, 0, l50, 4u32, l44)?;
                            ops::i32_store(vm, 0, l50, 8u32, l46)?;
                            ops::i64_store(vm, 0, l50, 16u32, l47)?;
                            ops::i32_store(vm, 0, l50, 24u32, l49)?;
                            l51 = l50;
                            return Ok(l51);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                            l52 = s_i32_0;
                            l53 = l6;
                            l54 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                            l56 = l55;
                            l57 = l2;
                            l58 = l52;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, l53)?;
                            ops::i32_store8(vm, 0, l59, 4u32, l54)?;
                            ops::i32_store(vm, 0, l59, 8u32, l56)?;
                            ops::i64_store(vm, 0, l59, 16u32, l57)?;
                            ops::i32_store(vm, 0, l59, 24u32, l58)?;
                            l60 = l59;
                            return Ok(l60);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
        }
    }
    'blk_9: {
        if ops::i64_ge_u(l40, l39) != 0 {
            l61 = l6;
            vm.deduct_1(host)?;
            l62 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            l64 = l63;
            l65 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 65i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l66, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l66, 24u32, 2338615488418245733i64)?;
            ops::i64_store(vm, 0, l66, 32u32, 7575157263497262171i64)?;
            ops::i64_store(vm, 0, l66, 40u32, 8315178114073370734i64)?;
            ops::i64_store(vm, 0, l66, 48u32, 7957695015159098981i64)?;
            ops::i64_store(vm, 0, l66, 56u32, 8316297073563890464i64)?;
            ops::i32_store8(vm, 0, l66, 64u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l66, host)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l61)?;
            ops::i32_store8(vm, 0, l68, 4u32, l62)?;
            ops::i32_store(vm, 0, l68, 8u32, l64)?;
            ops::i64_store(vm, 0, l68, 16u32, l65)?;
            ops::i32_store(vm, 0, l68, 24u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l40, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            l70 = 1i64;
            l40 = ops::i64_add(l40, 1i64);
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    'blk_13: {
                        if ops::i64_lt_u(l40, l39) != 0 {
                            s_i32_0 = ops::i64_gt_u(l70, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l40, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l71 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l71, 255i32) != 0 {
                            l40 = ops::i64_add(l40, 2i64);
                        } else {
                            'blk_15: {
                                if ops::i32_eq(l71, 262i32) != 0 {
                                    l70 = ops::i64_add(l70, 1i64);
                                } else {
                                    'blk_16: {
                                        if ops::i32_eq(l71, 263i32) != 0 {
                                            l70 = ops::i64_sub(l70, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l40 = ops::i64_add(l40, 1i64);
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
            l40 = ops::i64_add(l40, 1i64);
        }
    }
    l72 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
    l73 = l74;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l40, l39)) != 0 {
                break 'blk_17;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l40, host)?;
            l40 = s_i64_0;
            'blk_19: {
                if ops::i64_ge_u(l40, l39) != 0 {
                    break 'blk_17;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l40, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 312i32) != 0 {
                    l40 = ops::i64_add(l40, 1i64);
                    continue 'blk_18;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l1, l40, l4, l5, host)?;
            l75 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l75, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l76 = l75;
                    return Ok(l76);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l75, 16u32)?;
            l40 = s_i64_0;
            'blk_22: {
                if l5 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l77 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                    'blk_23: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                            l78 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l78, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l75, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_24: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l79 = l6;
                                    l80 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                                    l81 = s_i32_0;
                                    l82 = l38;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                                    l84 = l83;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, l79)?;
                                    ops::i32_store8(vm, 0, l85, 4u32, l80)?;
                                    ops::i32_store(vm, 0, l85, 8u32, l81)?;
                                    ops::i64_store(vm, 0, l85, 16u32, l82)?;
                                    ops::i32_store(vm, 0, l85, 24u32, l84)?;
                                    l86 = l85;
                                    return Ok(l86);
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                            l87 = s_i32_0;
                        }
                    }
                } else {
                    l88 = l6;
                    l89 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                    l90 = s_i32_0;
                    l91 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                    l93 = l92;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store(vm, 0, l94, 0u32, l88)?;
                    ops::i32_store8(vm, 0, l94, 4u32, l89)?;
                    ops::i32_store(vm, 0, l94, 8u32, l90)?;
                    ops::i64_store(vm, 0, l94, 16u32, l91)?;
                    ops::i32_store(vm, 0, l94, 24u32, l93)?;
                    l95 = l94;
                    return Ok(l95);
                }
            }
            'blk_25: {
                if ops::i32_eqz(l72) != 0 {
                    l72 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                    l73 = s_i32_0;
                } else {
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_26: {
        if ops::i32_eqz(l5) != 0 {
            s_i32_0 = l72;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l96 = l6;
            l97 = 1i32;
            l98 = l73;
            l99 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l96)?;
            ops::i32_store8(vm, 0, l102, 4u32, l97)?;
            ops::i32_store(vm, 0, l102, 8u32, l98)?;
            ops::i64_store(vm, 0, l102, 16u32, l99)?;
            ops::i32_store(vm, 0, l102, 24u32, l101)?;
            l103 = l102;
            return Ok(l103);
        } else {
        }
    }
    l104 = l6;
    l105 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l106 = s_i32_0;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    l107 = l106;
    l108 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 73i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 57i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 57i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l109, 16u32, 7521983764430352206i64)?;
    ops::i64_store(vm, 0, l109, 24u32, 8246202458559704681i64)?;
    ops::i64_store(vm, 0, l109, 32u32, 7598805623977112421i64)?;
    ops::i64_store(vm, 0, l109, 40u32, 7236850772546186863i64)?;
    ops::i64_store(vm, 0, l109, 48u32, 3684053639442098464i64)?;
    ops::i64_store(vm, 0, l109, 56u32, 7152877784033933113i64)?;
    ops::i64_store(vm, 0, l109, 64u32, 8316297072436720928i64)?;
    ops::i32_store8(vm, 0, l109, 72u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l109, host)?;
    l110 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, l104)?;
    ops::i32_store8(vm, 0, l111, 4u32, l105)?;
    ops::i32_store(vm, 0, l111, 8u32, l107)?;
    ops::i64_store(vm, 0, l111, 16u32, l108)?;
    ops::i32_store(vm, 0, l111, 24u32, l110)?;
    l112 = l111;
    return Ok(l112);
    }

    #[inline(never)]
    pub fn f_e876147b5c3d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l40: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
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
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l9 = s_i32_0;
            l10 = l6;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = l5;
            l15 = l2;
            l16 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l10)?;
            ops::i32_store8(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l13)?;
            ops::i32_store(vm, 0, l17, 12u32, l14)?;
            ops::i64_store(vm, 0, l17, 16u32, l15)?;
            ops::i32_store(vm, 0, l17, 24u32, l16)?;
            l18 = l17;
            return Ok(l18);
        }
    }
    l19 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l19, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, s_i64_1, host)?;
    l20 = s_i64_0;
    'blk_2: {
        if ops::i64_lt_u(l20, l3) != 0 {
            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l20, s_i32_3, host)?;
            l21 = 1114381i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l6, s_i32_1, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l25 = l6;
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    l29 = l5;
                    l30 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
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
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 6usize, l6, l1, ops::i64_add(l20, 1i64), l5, 0i32, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l35 = l6;
                            l36 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                            l38 = l37;
                            l39 = l5;
                            l40 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 24u32)?;
                            l41 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, l35)?;
                            ops::i32_store8(vm, 0, l42, 4u32, l36)?;
                            ops::i32_store(vm, 0, l42, 8u32, l38)?;
                            ops::i32_store(vm, 0, l42, 12u32, l39)?;
                            ops::i64_store(vm, 0, l42, 16u32, l40)?;
                            ops::i32_store(vm, 0, l42, 24u32, l41)?;
                            l43 = l42;
                            return Ok(l43);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                    l44 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l44, l5, host)?;
                    l45 = l4;
                    s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                    l46 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l34, 8u32)?;
                    l47 = s_i32_1;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_1;
                    ops::i64_store(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store(vm, 0, l48, 8u32, l46)?;
                    ops::i32_store(vm, 0, l48, 12u32, l47)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l44, l48, host)?;
                    l49 = l6;
                    l50 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l44, host)?;
                    l53 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l34, 16u32)?;
                    l54 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l49)?;
                    ops::i32_store8(vm, 0, l57, 4u32, l50)?;
                    ops::i32_store(vm, 0, l57, 8u32, l52)?;
                    ops::i32_store(vm, 0, l57, 12u32, l53)?;
                    ops::i64_store(vm, 0, l57, 16u32, l54)?;
                    ops::i32_store(vm, 0, l57, 24u32, l56)?;
                    l58 = l57;
                    return Ok(l58);
                } else {
                }
            }
        } else {
        }
    }
    l59 = l1;
    l60 = l2;
    s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
    l61 = s_i64_0;
    'blk_6: {
        if ops::i64_le_u(l60, l61) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
            s_i32_0 = ops::i64_le_u(l61, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l62 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l59, l60, l61, host)?;
            l63 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l62)?;
            ops::i32_store(vm, 0, l64, 4u32, l63)?;
            s_i32_0 = l64;
        } else {
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l68 = s_i32_0;
            ops::i32_store8(vm, 0, l68, 0u32, l65)?;
            ops::i32_store(vm, 0, l68, 4u32, l67)?;
            s_i32_0 = l68;
        }
    }
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
            l70 = s_i32_0;
            s_i32_0 = l70;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            s_i32_0 = l71;
        }
    }
    l72 = s_i32_0;
    l73 = l6;
    l74 = 1i32;
    l75 = l72;
    l76 = l5;
    s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
    l77 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l73)?;
    ops::i32_store8(vm, 0, l80, 4u32, l74)?;
    ops::i32_store(vm, 0, l80, 8u32, l75)?;
    ops::i32_store(vm, 0, l80, 12u32, l76)?;
    ops::i64_store(vm, 0, l80, 16u32, l77)?;
    ops::i32_store(vm, 0, l80, 24u32, l79)?;
    l81 = l80;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_3ab216b11d29(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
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
    let mut l40: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l7 = s_i64_0;
    l8 = 0i32;
    'blk_1: {
        if ops::i64_lt_u(l7, l3) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l7, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l7, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l10 = s_i32_0;
            s_i32_0 = l10;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l11 = s_i32_0;
            l12 = l6;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            l16 = l5;
            l17 = l2;
            l18 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l12)?;
            ops::i32_store8(vm, 0, l19, 4u32, l13)?;
            ops::i32_store(vm, 0, l19, 8u32, l15)?;
            ops::i32_store(vm, 0, l19, 12u32, l16)?;
            ops::i64_store(vm, 0, l19, 16u32, l17)?;
            ops::i32_store(vm, 0, l19, 24u32, l18)?;
            l20 = l19;
            return Ok(l20);
        }
    }
    l21 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l21, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l7 = s_i64_0;
    'blk_4: {
        if l8 != 0 {
            'blk_5: {
                if ops::i64_ge_u(l7, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l7, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l22 = l6;
                    l23 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    l25 = l24;
                    l26 = l5;
                    l27 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 53i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 37i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l28, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l28, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l28, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l28, 40u32, 7021147503595776358i64)?;
                    ops::i32_store8(vm, 0, l28, 48u32, 114i32)?;
                    ops::i32_store8(vm, 0, l28, 49u32, 97i32)?;
                    ops::i32_store8(vm, 0, l28, 50u32, 109i32)?;
                    ops::i32_store8(vm, 0, l28, 51u32, 101i32)?;
                    ops::i32_store8(vm, 0, l28, 52u32, 116i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 33i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l29, 16u32, 7020021577745986149i64)?;
                    ops::i64_store(vm, 0, l29, 24u32, 7451613997850060654i64)?;
                    ops::i32_store8(vm, 0, l29, 32u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l29, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l23)?;
                    ops::i32_store(vm, 0, l31, 8u32, l25)?;
                    ops::i32_store(vm, 0, l31, 12u32, l26)?;
                    ops::i64_store(vm, 0, l31, 16u32, l27)?;
                    ops::i32_store(vm, 0, l31, 24u32, l30)?;
                    l32 = l31;
                    return Ok(l32);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    l33 = 0i32;
    'blk_7: {
        if ops::i64_lt_u(l7, l3) != 0 {
            vm.deduct_1(host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l7, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l33 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l1, l7, l5, 0i32, host)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l35 = l6;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            l39 = l5;
            l40 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l34, 24u32)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l35)?;
            ops::i32_store8(vm, 0, l42, 4u32, l36)?;
            ops::i32_store(vm, 0, l42, 8u32, l38)?;
            ops::i32_store(vm, 0, l42, 12u32, l39)?;
            ops::i64_store(vm, 0, l42, 16u32, l40)?;
            ops::i32_store(vm, 0, l42, 24u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l34, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l7 = s_i64_0;
    'blk_10: {
        if l33 != 0 {
            'blk_11: {
                if ops::i64_ge_u(l7, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l7, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l44 = l6;
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    l48 = l5;
                    l49 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 53i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 37i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l50, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l50, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l50, 40u32, 8079568156980634995i64)?;
                    ops::i32_store8(vm, 0, l50, 48u32, 97i32)?;
                    ops::i32_store8(vm, 0, l50, 49u32, 114i32)?;
                    ops::i32_store8(vm, 0, l50, 50u32, 97i32)?;
                    ops::i32_store8(vm, 0, l50, 51u32, 109i32)?;
                    ops::i32_store8(vm, 0, l50, 52u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 34i32, host)?;
                    l51 = s_i32_1;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 7791348753145947508i64)?;
                    ops::i64_store(vm, 0, l51, 24u32, 7598543857531711073i64)?;
                    ops::i32_store8(vm, 0, l51, 32u32, 103i32)?;
                    ops::i32_store8(vm, 0, l51, 33u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l50, l51, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, l44)?;
                    ops::i32_store8(vm, 0, l53, 4u32, l45)?;
                    ops::i32_store(vm, 0, l53, 8u32, l47)?;
                    ops::i32_store(vm, 0, l53, 12u32, l48)?;
                    ops::i64_store(vm, 0, l53, 16u32, l49)?;
                    ops::i32_store(vm, 0, l53, 24u32, l52)?;
                    l54 = l53;
                    return Ok(l54);
                } else {
                }
            }
            l7 = ops::i64_add(l7, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l55 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l55, l5, host)?;
    l56 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
    l57 = s_i32_1;
    s_i32_1 = ops::i32_load(vm, 0, l34, 8u32)?;
    vm.deduct_1(host)?;
    l58 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l59 = s_i32_1;
    ops::i64_store(vm, 0, l59, 0u32, l56)?;
    ops::i32_store(vm, 0, l59, 8u32, l57)?;
    ops::i32_store(vm, 0, l59, 12u32, l58)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l55, l59, host)?;
    l60 = l6;
    l61 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l55, host)?;
    l64 = s_i32_0;
    l65 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l66 = s_i32_0;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    l67 = l66;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, l60)?;
    ops::i32_store8(vm, 0, l68, 4u32, l61)?;
    ops::i32_store(vm, 0, l68, 8u32, l63)?;
    ops::i32_store(vm, 0, l68, 12u32, l64)?;
    ops::i64_store(vm, 0, l68, 16u32, l65)?;
    ops::i32_store(vm, 0, l68, 24u32, l67)?;
    l69 = l68;
    return Ok(l69);
    }

    #[inline(never)]
    pub fn f_e5a4fbbfe0d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l5;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l4;
            l12 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store8(vm, 0, l14, 4u32, l8)?;
            ops::i32_store(vm, 0, l14, 8u32, l10)?;
            ops::i32_store(vm, 0, l14, 12u32, l11)?;
            ops::i64_store(vm, 0, l14, 16u32, l12)?;
            ops::i32_store(vm, 0, l14, 24u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 4usize, l5, l1, l3, l4, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l17 = l5;
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = l4;
            l22 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l16, 24u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l17)?;
            ops::i32_store8(vm, 0, l24, 4u32, l18)?;
            ops::i32_store(vm, 0, l24, 8u32, l20)?;
            ops::i32_store(vm, 0, l24, 12u32, l21)?;
            ops::i64_store(vm, 0, l24, 16u32, l22)?;
            ops::i32_store(vm, 0, l24, 24u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l26 = l1;
            l27 = l3;
            s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
            l28 = s_i64_0;
            'blk_4: {
                if ops::i64_le_u(l27, l28) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l28, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l29 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l26, l27, l28, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l29)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = l31;
                } else {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store8(vm, 0, l35, 0u32, l32)?;
                    ops::i32_store(vm, 0, l35, 4u32, l34)?;
                    s_i32_0 = l35;
                }
            }
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 5u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l6, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, s_i32_1, l37, host)?;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l6, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, s_i32_1, l37, host)?;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l39 = l5;
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            l43 = l4;
                            l44 = l3;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, l39)?;
                            ops::i32_store8(vm, 0, l46, 4u32, l40)?;
                            ops::i32_store(vm, 0, l46, 8u32, l42)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l46, 12u32, l43)?;
                            ops::i64_store(vm, 0, l46, 16u32, l44)?;
                            ops::i32_store(vm, 0, l46, 24u32, l45)?;
                            l47 = l46;
                            return Ok(l47);
                        } else {
                        }
                    }
                    l48 = l5;
                    l49 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l50 = s_i32_0;
                    l51 = l4;
                    s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
                    l52 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, l48)?;
                    ops::i32_store8(vm, 0, l55, 4u32, l49)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l55, 8u32, l50)?;
                    ops::i32_store(vm, 0, l55, 12u32, l51)?;
                    ops::i64_store(vm, 0, l55, 16u32, l52)?;
                    ops::i32_store(vm, 0, l55, 24u32, l54)?;
                    l56 = l55;
                    return Ok(l56);
                } else {
                }
            }
        } else {
        }
    }
    l57 = l5;
    l58 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
    l59 = s_i32_0;
    l60 = l4;
    s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
    l61 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l57)?;
    ops::i32_store8(vm, 0, l64, 4u32, l58)?;
    ops::i32_store(vm, 0, l64, 8u32, l59)?;
    ops::i32_store(vm, 0, l64, 12u32, l60)?;
    ops::i64_store(vm, 0, l64, 16u32, l61)?;
    ops::i32_store(vm, 0, l64, 24u32, l63)?;
    l65 = l64;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_0717950c6984(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1114652i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 1114388i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    l11 = 1114509i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    l15 = 1114673i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l19, 16u32, l6)?;
    ops::i32_store(vm, 0, l19, 20u32, l10)?;
    ops::i32_store(vm, 0, l19, 24u32, l14)?;
    ops::i32_store(vm, 0, l19, 28u32, l18)?;
    l20 = l19;
    l21 = l20;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l2, l1, l25, host)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l26, 5u32)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l27 = l26;
                        return Ok(l27);
                    } else {
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = l2;
    l29 = 1i32;
    l30 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, l28)?;
    ops::i32_store8(vm, 0, l33, 4u32, l29)?;
    ops::i32_store8(vm, 0, l33, 5u32, l30)?;
    ops::i32_store(vm, 0, l33, 8u32, l32)?;
    l34 = l33;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_15f8c38bc8e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    l8 = l1;
    l9 = l2;
    l10 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, l4)?;
    ops::i32_store8(vm, 0, l11, 4u32, l5)?;
    ops::i32_store(vm, 0, l11, 8u32, l7)?;
    ops::i32_store(vm, 0, l11, 12u32, l8)?;
    ops::i64_store(vm, 0, l11, 16u32, l9)?;
    ops::i32_store(vm, 0, l11, 24u32, l10)?;
    l12 = l11;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_fba7e0fac21e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = ops::i64_add(l3, 1i64);
    'blk_1: {
        if ops::i64_ge_u(l6, l4) != 0 {
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l7 = s_i32_3;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 7453010347657421124i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 2334395545444115744i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7955925875246722932i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 8458727000962712608i64)?;
            ops::i32_store8(vm, 0, l7, 48u32, 109i32)?;
            ops::i32_store8(vm, 0, l7, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l7, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l7, 51u32, 116i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l3;
            let __t3 = s_i32_3;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, s_i32_2, host)?;
    l8 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l2, 2239i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = ops::i64_add(l3, 2i64);
            'blk_4: {
                if ops::i64_ge_u(l9, l4) != 0 {
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 60i32, host)?;
                    l10 = s_i32_3;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 44i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 44i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l10, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l10, 24u32, 2320819672387372064i64)?;
                    ops::i64_store(vm, 0, l10, 32u32, 7152877783871678049i64)?;
                    ops::i64_store(vm, 0, l10, 40u32, 7955925646770844192i64)?;
                    ops::i64_store(vm, 0, l10, 48u32, 8458727000962712608i64)?;
                    ops::i32_store8(vm, 0, l10, 56u32, 109i32)?;
                    ops::i32_store8(vm, 0, l10, 57u32, 101i32)?;
                    ops::i32_store8(vm, 0, l10, 58u32, 110i32)?;
                    ops::i32_store8(vm, 0, l10, 59u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l10, host)?;
                    let __t4 = l0;
                    let __t5 = l5;
                    let __t6 = l3;
                    let __t7 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t4, __t5, __t6, __t7);
                } else {
                }
            }
            l11 = l0;
            l12 = 1i32;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l9, s_i32_2, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 16u32, l13)?;
            l15 = l14;
            l16 = l5;
            l17 = ops::i64_add(l9, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l11)?;
            ops::i32_store8(vm, 0, l20, 4u32, l12)?;
            ops::i32_store(vm, 0, l20, 8u32, l15)?;
            ops::i32_store(vm, 0, l20, 12u32, l16)?;
            ops::i64_store(vm, 0, l20, 16u32, l17)?;
            ops::i32_store(vm, 0, l20, 24u32, l19)?;
            l21 = l20;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
        } else {
        }
    }
    l22 = l0;
    l23 = 1i32;
    l24 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 16u32, l24)?;
    l26 = l25;
    l27 = l5;
    l28 = ops::i64_add(l6, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    l30 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, l22)?;
    ops::i32_store8(vm, 0, l31, 4u32, l23)?;
    ops::i32_store(vm, 0, l31, 8u32, l26)?;
    ops::i32_store(vm, 0, l31, 12u32, l27)?;
    ops::i64_store(vm, 0, l31, 16u32, l28)?;
    ops::i32_store(vm, 0, l31, 24u32, l30)?;
    l32 = l31;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
    }

    #[inline(never)]
    pub fn f_fba7e0fac21e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fba7e0fac21e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_32aca949f823(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1114348i64;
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
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l2;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 3689046655486682213i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 7214877027816972342i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 2987133834760643439i64)?;
            ops::i64_store(vm, 0, l11, 48u32, 8391735975095138080i64)?;
            ops::i32_store8(vm, 0, l11, 56u32, 32i32)?;
            ops::i32_store8(vm, 0, l11, 57u32, 109i32)?;
            ops::i32_store8(vm, 0, l11, 58u32, 97i32)?;
            ops::i32_store8(vm, 0, l11, 59u32, 116i32)?;
            ops::i32_store8(vm, 0, l11, 60u32, 99i32)?;
            ops::i32_store8(vm, 0, l11, 61u32, 104i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 3611996045403713129i64)?;
            ops::i32_store8(vm, 0, l12, 24u32, 51i32)?;
            ops::i32_store8(vm, 0, l12, 25u32, 53i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l8)?;
            ops::i32_store8(vm, 0, l14, 4u32, l9)?;
            ops::i32_store8(vm, 0, l14, 5u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114654i64;
    l17 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_2;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l2, l1, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l21 = l2;
            l22 = 0i32;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 3761948674454742117i64)?;
            ops::i64_store(vm, 0, l24, 32u32, 2338610071789379634i64)?;
            ops::i64_store(vm, 0, l24, 40u32, 7594873770396181609i64)?;
            ops::i64_store(vm, 0, l24, 48u32, 7309464668146266725i64)?;
            ops::i32_store8(vm, 0, l24, 56u32, 41i32)?;
            ops::i32_store8(vm, 0, l24, 57u32, 32i32)?;
            ops::i32_store8(vm, 0, l24, 58u32, 119i32)?;
            ops::i32_store8(vm, 0, l24, 59u32, 105i32)?;
            ops::i32_store8(vm, 0, l24, 60u32, 116i32)?;
            ops::i32_store8(vm, 0, l24, 61u32, 104i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 7166460028377134447i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 2333783937872980328i64)?;
            ops::i32_store8(vm, 0, l25, 32u32, 53i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l25, 33u32, 52i32)?;
            ops::i32_store8(vm, 0, l25, 34u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l24, l25, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l21)?;
            ops::i32_store8(vm, 0, l27, 4u32, l22)?;
            ops::i32_store8(vm, 0, l27, 5u32, l23)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    l29 = l2;
    l30 = 1i32;
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l29)?;
    ops::i32_store8(vm, 0, l34, 4u32, l30)?;
    ops::i32_store8(vm, 0, l34, 5u32, l31)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_144e254f3ab4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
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
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, 0i64, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l6, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l6, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l6, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l6, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l6, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l6, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l6, 53u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 4u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l12, host)?;
    l13 = s_i32_0;
    l14 = 1116720i64;
    l15 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l16 = s_i32_2;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l13, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l2;
            l19 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l18)?;
            ops::i32_store8(vm, 0, l21, 4u32, l19)?;
            ops::i32_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l23 = l2;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 66i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 2338621054691339372i64)?;
            ops::i64_store(vm, 0, l25, 48u32, 7599578554797876578i64)?;
            ops::i64_store(vm, 0, l25, 56u32, 3905219437600467060i64)?;
            ops::i32_store8(vm, 0, l25, 64u32, 48i32)?;
            ops::i32_store8(vm, 0, l25, 65u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l23)?;
            ops::i32_store8(vm, 0, l27, 4u32, l24)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l29 = l2;
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 66i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l31, 24u32, 6081951220957991779i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l31, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l31, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l31, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l31, 56u32, 7308626857453232221i64)?;
            ops::i32_store8(vm, 0, l31, 64u32, 110i32)?;
            ops::i32_store8(vm, 0, l31, 65u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l29)?;
            ops::i32_store8(vm, 0, l33, 4u32, l30)?;
            ops::i32_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    l35 = 0i32;
    l36 = 1114112i64;
    l37 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l38 = s_i32_2;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l38, host)?;
    l39 = 1114370i64;
    l40 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l41, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l35 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    l42 = l1;
    l43 = l3;
    l44 = 1114112i64;
    l45 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_2;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l46, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l47, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l47, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, s_i32_1, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l49 = l2;
                    l50 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store8(vm, 0, l52, 4u32, l50)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                    l42 = s_i32_0;
                    l43 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l42, l43, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l56 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l43, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l56, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
            l57 = s_i32_0;
            l58 = l2;
            l59 = 0i32;
            l60 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, l58)?;
            ops::i32_store8(vm, 0, l61, 4u32, l59)?;
            ops::i32_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            return Ok(l62);
        }
    }
    l54 = s_i32_0;
    'blk_12: {
        if l35 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l63 = 1114112i64;
                    l64 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_2;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l65, host)?;
                    l66 = 1114371i64;
                    l67 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_1;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l68, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l69 = l2;
                    l70 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 37i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l71, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l71, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l71, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l71, 40u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l71, 48u32, 114i32)?;
                    ops::i32_store8(vm, 0, l71, 49u32, 32i32)?;
                    ops::i32_store8(vm, 0, l71, 50u32, 99i32)?;
                    ops::i32_store8(vm, 0, l71, 51u32, 111i32)?;
                    ops::i32_store8(vm, 0, l71, 52u32, 110i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l72 = s_i32_1;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l72, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l72, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l72, 41u32, 84i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l72, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l72, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l72, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l72, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l72, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l71, l72, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l73 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, l69)?;
                    ops::i32_store8(vm, 0, l74, 4u32, l70)?;
                    ops::i32_store(vm, 0, l74, 8u32, l73)?;
                    l75 = l74;
                    return Ok(l75);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_15: {
        if ops::i64_ne(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l76 = l2;
            l77 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l78, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l78, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l78, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l78, 40u32, 8243122676036563822i64)?;
            ops::i64_store(vm, 0, l78, 48u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l78, 56u32, 68i32)?;
            ops::i32_store8(vm, 0, l78, 57u32, 99i32)?;
            ops::i32_store8(vm, 0, l78, 58u32, 83i32)?;
            ops::i32_store8(vm, 0, l78, 59u32, 116i32)?;
            ops::i32_store8(vm, 0, l78, 60u32, 114i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l79 = s_i32_1;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l79, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l79, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l79, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l79, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l79, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l79, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l78, l79, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, l76)?;
            ops::i32_store8(vm, 0, l81, 4u32, l77)?;
            ops::i32_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            return Ok(l82);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l83 = 1114112i64;
            l84 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_2;
            ops::i64_store(vm, 0, l85, 0u32, l83)?;
            ops::i64_store(vm, 0, l85, 8u32, l84)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l54, 0i64, l85, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l86 = 1114112i64;
            l87 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_2;
            ops::i64_store(vm, 0, l88, 0u32, l86)?;
            ops::i64_store(vm, 0, l88, 8u32, l87)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l54, 0i64, l88, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l89, host)?;
            l90 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l91 = l2;
                    l92 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                    l93 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store(vm, 0, l94, 0u32, l91)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l94, 4u32, l92)?;
                    ops::i32_store(vm, 0, l94, 8u32, l93)?;
                    l95 = l94;
                    return Ok(l95);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                    l96 = s_i32_0;
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l96, 0i64, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l97 = s_i32_0;
                    vm.deduct_1(host)?;
                    'blk_20: {
                        if ops::i32_ge_u(l97, 584i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l97, 593i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l97, 610i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l97, 627i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l97, 638i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_25: {
                                                        if ops::i32_eq(l97, 645i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_eq(l97, 646i32);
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
                    l98 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l98) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l96, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_28: {
                        if s_i32_0 != 0 {
                            l54 = l96;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l54, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l99 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l2, l54, l99, host)?;
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l101 = l2;
                    l102 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l100, 8u32)?;
                    l103 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, l101)?;
                    ops::i32_store8(vm, 0, l104, 4u32, l102)?;
                    ops::i32_store(vm, 0, l104, 8u32, l103)?;
                    l105 = l104;
                    return Ok(l105);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l100, 8u32)?;
            l54 = s_i32_0;
        } else {
        }
    }
    l106 = l2;
    l107 = 1i32;
    l108 = l54;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, l106)?;
    ops::i32_store8(vm, 0, l109, 4u32, l107)?;
    ops::i32_store(vm, 0, l109, 8u32, l108)?;
    l110 = l109;
    return Ok(l110);
    }

    #[inline(never)]
    pub fn f_33ae85314f77(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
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
    let mut l83: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l6, 40u32, 7165055622724282226i64)?;
            ops::i64_store(vm, 0, l6, 48u32, 8026294645344791925i64)?;
            ops::i32_store8(vm, 0, l6, 56u32, 110i32)?;
            ops::i32_store8(vm, 0, l6, 57u32, 116i32)?;
            ops::i32_store8(vm, 0, l6, 58u32, 97i32)?;
            ops::i32_store8(vm, 0, l6, 59u32, 105i32)?;
            ops::i32_store8(vm, 0, l6, 60u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 7311705185018847347i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 2334391151659087203i64)?;
            ops::i32_store8(vm, 0, l7, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 34u32, 107i32)?;
            ops::i32_store8(vm, 0, l7, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l7, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l7, 37u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store8(vm, 0, l9, 4u32, l5)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l3, 0i64, l13, host)?;
    l14 = s_i32_0;
    l16 = 1114753i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l18, host)?;
    l15 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l15) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
            l19 = 8589934592i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l21, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l22 = 1114753i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l2, l14, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l26 = l2;
                    l27 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l26)?;
                    ops::i32_store8(vm, 0, l29, 4u32, l27)?;
                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    return Ok(l30);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
            l15 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l15) != 0 {
            l31 = l2;
            l32 = 1i32;
            l33 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l31)?;
            ops::i32_store8(vm, 0, l34, 4u32, l32)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            vm.deduct_1(host)?;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l36 = s_i32_0;
    l37 = 1114753i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, l39, host)?;
    vm.deduct_1(host)?;
    l40 = l3;
    l41 = 1i64;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l42 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l41, l42) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
            s_i32_0 = ops::i64_le_u(l42, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l40, l41, l42, host)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l43)?;
            ops::i32_store(vm, 0, l45, 4u32, l44)?;
            s_i32_0 = l45;
        } else {
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l46)?;
            ops::i32_store(vm, 0, l49, 4u32, l48)?;
            s_i32_0 = l49;
        }
    }
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
            l51 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l36, l51, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l36, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l52, 0i64, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l2, host)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = l2;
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
            l62 = 0i64;
            s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
            'blk_11: {
                if ops::i64_lt_u(l62, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l63 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l61, l62, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l63)?;
                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                    s_i32_0 = l65;
                } else {
                    l66 = 0i32;
                    l67 = 0i64;
                    l68 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l66)?;
                    ops::i32_store(vm, 0, l71, 4u32, l70)?;
                    s_i32_0 = l71;
                }
            }
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l73, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l74 = l2;
                            l75 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                            ops::i32_store(vm, 0, l76, 4u32, 29i32)?;
                            ops::i32_store(vm, 0, l76, 8u32, 29i32)?;
                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l76, 16u32, 8026576111581163081i64)?;
                            ops::i64_store(vm, 0, l76, 24u32, 4909051611330737507i64)?;
                            ops::i64_store(vm, 0, l76, 32u32, 7597607967075475555i64)?;
                            ops::i32_store8(vm, 0, l76, 40u32, 110i32)?;
                            ops::i32_store8(vm, 0, l76, 41u32, 32i32)?;
                            ops::i32_store8(vm, 0, l76, 42u32, 101i32)?;
                            ops::i32_store8(vm, 0, l76, 43u32, 120i32)?;
                            ops::i32_store8(vm, 0, l76, 44u32, 99i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
                            l77 = s_i32_1;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l77, 16u32, 8386653723096802661i64)?;
                            ops::i64_store(vm, 0, l77, 24u32, 7957413521911019113i64)?;
                            ops::i64_store(vm, 0, l77, 32u32, 7310595060052026469i64)?;
                            ops::i32_store8(vm, 0, l77, 40u32, 109i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l78 = s_i32_2;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l78, 16u32, 8295745345496966944i64)?;
                            ops::i32_store8(vm, 0, l78, 24u32, 110i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l78, 25u32, 97i32)?;
                            ops::i32_store8(vm, 0, l78, 26u32, 112i32)?;
                            ops::i32_store8(vm, 0, l78, 27u32, 115i32)?;
                            ops::i32_store8(vm, 0, l78, 28u32, 104i32)?;
                            ops::i32_store8(vm, 0, l78, 29u32, 111i32)?;
                            ops::i32_store8(vm, 0, l78, 30u32, 116i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l77, l78, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l76, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, l74)?;
                            ops::i32_store8(vm, 0, l80, 4u32, l75)?;
                            ops::i32_store(vm, 0, l80, 8u32, l79)?;
                            l81 = l80;
                            return Ok(l81);
                        } else {
                        }
                    }
                } else {
                }
            }
            l82 = l3;
            s_i64_0 = ops::i64_load(vm, 0, l54, 8u32)?;
            l83 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l84 = ops::i64_extend_i32_u(s_i32_0);
            'blk_14: {
                if ops::i64_le_u(l83, l84) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l84, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l85 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l82, l83, l84, host)?;
                    l86 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l85)?;
                    ops::i32_store(vm, 0, l87, 4u32, l86)?;
                    s_i32_0 = l87;
                } else {
                    l88 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    l90 = l89;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l88)?;
                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                    s_i32_0 = l91;
                }
            }
            l92 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                    l93 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l93, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    s_i32_0 = l94;
                }
            }
            l3 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
            'blk_17: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l95 = l2;
                    l96 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 57i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l97, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l97, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l97, 32u32, 8315162648046563419i64)?;
                    ops::i64_store(vm, 0, l97, 40u32, 7957695015410037347i64)?;
                    ops::i64_store(vm, 0, l97, 48u32, 7306080439996325981i64)?;
                    ops::i32_store8(vm, 0, l97, 56u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l98 = s_i32_1;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l98, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l98, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l98, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l98, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l97, l98, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l99 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, l95)?;
                    ops::i32_store8(vm, 0, l100, 4u32, l96)?;
                    ops::i32_store(vm, 0, l100, 8u32, l99)?;
                    l101 = l100;
                    return Ok(l101);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                    l102 = s_i32_0;
                    l103 = l2;
                    l104 = 0i32;
                    l105 = l102;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, l103)?;
                    ops::i32_store8(vm, 0, l106, 4u32, l104)?;
                    ops::i32_store(vm, 0, l106, 8u32, l105)?;
                    l107 = l106;
                    return Ok(l107);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_18: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l108 = l2;
            l109 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l110 = s_i32_0;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 45i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l110, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l110, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l110, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l110, 40u32, 8749489599638892137i64)?;
            ops::i64_store(vm, 0, l110, 48u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l110, 56u32, 101i32)?;
            ops::i32_store8(vm, 0, l110, 57u32, 115i32)?;
            ops::i32_store8(vm, 0, l110, 58u32, 99i32)?;
            ops::i32_store8(vm, 0, l110, 59u32, 114i32)?;
            ops::i32_store8(vm, 0, l110, 60u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l111 = s_i32_1;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l111, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l111, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l111, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l110, l111, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l112 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l108)?;
            ops::i32_store8(vm, 0, l113, 4u32, l109)?;
            ops::i32_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            return Ok(l114);
        } else {
        }
    }
    l115 = l2;
    l116 = 1i32;
    l117 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, l115)?;
    ops::i32_store8(vm, 0, l118, 4u32, l116)?;
    ops::i32_store(vm, 0, l118, 8u32, l117)?;
    l119 = l118;
    vm.deduct_1(host)?;
    return Ok(l119);
    }

    #[inline(never)]
    pub fn f_99faf14cf36b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l4;
    l7 = 0i32;
    l8 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l9 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    l11 = l12;
    l13 = l3;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 17u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                'blk_6: {
                                    if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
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
                        l7 = 1i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 19u32)?;
                        l8 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 20u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 24u32)?;
                        l11 = s_i32_0;
                        break 'blk_1;
                    } else {
                    }
                }
            }
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_8: {
        if ops::i32_eqz(l7) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_9: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l5, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l19 = l5;
                            l20 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, l19)?;
                            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            l24 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, l23)?;
                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                            l26 = l25;
                            return Ok(l26);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l6 = s_i32_0;
                } else {
                }
            }
            l27 = l6;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l29 = s_i32_0;
            l30 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l30, l29) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
                    l31 = s_i32_0;
                    'blk_13: {
                        s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_14: {
                            if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_15: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, host)?;
                                l32 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                l5 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
                                'blk_16: {
                                    if s_i32_0 != 0 {
                                        l33 = l5;
                                        l34 = 0i32;
                                        s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                        l35 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                        l36 = s_i32_0;
                                        ops::i32_store(vm, 0, l36, 0u32, l33)?;
                                        ops::i32_store8(vm, 0, l36, 4u32, l34)?;
                                        ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                        l37 = l36;
                                        l38 = l6;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                        l39 = s_i32_0;
                                        ops::i32_store(vm, 0, l39, 0u32, l37)?;
                                        ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                        l40 = l39;
                                        return Ok(l40);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
                                'blk_17: {
                                    if s_i32_0 != 0 {
                                        l7 = 1i32;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l32, 5u32)?;
                                        l8 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                        l9 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                                        l11 = s_i32_0;
                                        break 'blk_11;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l30 = ops::i32_add(l30, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
        }
    }
    'blk_18: {
        if ops::i32_eqz(l7) != 0 {
            l41 = l5;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l43, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l43, 32u32, 5571869006667674669i64)?;
            ops::i64_store(vm, 0, l43, 40u32, 8390880615077995296i64)?;
            ops::i64_store(vm, 0, l43, 48u32, 7236850772546187877i64)?;
            ops::i32_store8(vm, 0, l43, 56u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 7310595060052029033i64)?;
            ops::i64_store(vm, 0, l44, 24u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l44, 32u32, 8390039475830484595i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l41)?;
            ops::i32_store8(vm, 0, l46, 4u32, l42)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            l48 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l47)?;
            ops::i32_store(vm, 0, l49, 4u32, l48)?;
            l50 = l49;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, l51, 0i32, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l53 = l52;
            l54 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l53)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l55, 4u32, l54)?;
            l56 = l55;
            return Ok(l56);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l52, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
    vm.deduct_1(host)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l58 = l57;
            l59 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l58)?;
            ops::i32_store(vm, 0, l60, 4u32, l59)?;
            l61 = l60;
            return Ok(l61);
        } else {
        }
    }
    'blk_21: {
        if l8 != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l57, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l5, l11, s_i32_2, host)?;
        } else {
            s_i32_2 = ops::i32_load(vm, 0, l57, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l5, l9, s_i32_2, host)?;
        }
    }
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
    'blk_22: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l63 = l5;
            l64 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l62, 12u32)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, l63)?;
            ops::i32_store8(vm, 0, l66, 4u32, l64)?;
            ops::i32_store(vm, 0, l66, 8u32, l65)?;
            l67 = l66;
            l68 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l67)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            l70 = l69;
            return Ok(l70);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l62, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l5, s_i32_1, l2, host)?;
    l71 = s_i32_0;
    l72 = l71;
    l73 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, l72)?;
    ops::i32_store(vm, 0, l74, 4u32, l73)?;
    l75 = l74;
    return Ok(l75);
    }

}
