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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_13`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_42491ba67e87_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l85, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l85, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l85, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l85, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l85, 48u32, 8101242550510120480i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
            l86 = s_i32_1;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l86, 16u32, 7310595060052031860i64)?;
            ops::i32_store8(vm, 0, l86, 24u32, 109i32)?;
            ops::i32_store8(vm, 0, l86, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l86, 26u32, 103i32)?;
            ops::i32_store8(vm, 0, l86, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l86, 28u32, 97i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l85, l86, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
            l87 = s_i32_1;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l87, 16u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l87, 24u32, 104i32)?;
            ops::i32_store8(vm, 0, l87, 25u32, 111i32)?;
            ops::i32_store8(vm, 0, l87, 26u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l87, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t0);
        } else {
        }
    }
    l88 = 0i32;
    l89 = l64;
    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
    vm.deduct_1(host)?;
    l90 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
    l91 = s_i32_0;
    l92 = 0i32;
    'blk_15: {
        'blk_16: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l92, l91) != 0 {
                break 'blk_15;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l90, ops::i32_mul(l92, 4i32)), 0u32)?;
            l93 = s_i32_0;
            'blk_17: {
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l93, s_i32_1, host)?;
                'blk_18: {
                    if s_i32_0 != 0 {
                        l88 = 1i32;
                    } else {
                    }
                }
            }
            l92 = ops::i32_add(l92, 1i32);
            continue 'blk_16;
            break 'blk_16;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l95 = s_i32_0;
    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
    l94 = l95;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    l96 = l97;
    'blk_19: {
        if l88 != 0 {
            l98 = 1116039i64;
            l99 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l100 = s_i32_2;
            ops::i64_store(vm, 0, l100, 0u32, l98)?;
            ops::i64_store(vm, 0, l100, 8u32, l99)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l1, l64, l100, host)?;
            l101 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l101, 4u32)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l102 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    s_i32_0 = ops::i32_load(vm, 0, l101, 12u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, l102)?;
                    ops::i32_store(vm, 0, l106, 4u32, l104)?;
                    ops::i32_store(vm, 0, l106, 8u32, l105)?;
                    l107 = l106;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l107));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l101, 8u32)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
            'blk_21: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l1, host)?;
                    l108 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 4u32)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l109 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            l111 = l110;
                            s_i32_0 = ops::i32_load(vm, 0, l108, 12u32)?;
                            l112 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store(vm, 0, l113, 0u32, l109)?;
                            ops::i32_store(vm, 0, l113, 4u32, l111)?;
                            ops::i32_store(vm, 0, l113, 8u32, l112)?;
                            l114 = l113;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l114));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l108, 8u32)?;
                    l96 = s_i32_0;
                    l115 = 1116039i64;
                    l116 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l117 = s_i32_3;
                    ops::i64_store(vm, 0, l117, 0u32, l115)?;
                    ops::i64_store(vm, 0, l117, 8u32, l116)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l96, l64, l117, host)?;
                    l118 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l118, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l118, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l119 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l120 = s_i32_0;
                            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                            l121 = l120;
                            s_i32_0 = ops::i32_load(vm, 0, l118, 12u32)?;
                            l122 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l123 = s_i32_0;
                            ops::i32_store(vm, 0, l123, 0u32, l119)?;
                            ops::i32_store(vm, 0, l123, 4u32, l121)?;
                            ops::i32_store(vm, 0, l123, 8u32, l122)?;
                            l124 = l123;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l124));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l118, 8u32)?;
                    l94 = s_i32_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
    'blk_24: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_4 = vm.get_mapped_i32(g_map, 2usize)?;
            vm.deduct_1(host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l125 = s_i32_6;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 21usize, l1, l16, 0i64, 0i32, s_i32_4, 0i64, l125, host)?;
            l126 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 4u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l127 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    l129 = l128;
                    s_i32_0 = ops::i32_load(vm, 0, l126, 24u32)?;
                    l130 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store(vm, 0, l131, 0u32, l127)?;
                    ops::i32_store(vm, 0, l131, 4u32, l129)?;
                    ops::i32_store(vm, 0, l131, 8u32, l130)?;
                    l132 = l131;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l132));
                } else {
                }
            }
            l133 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l134 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l135 = s_i32_0;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            l136 = l135;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l137 = s_i32_0;
            ops::i32_store(vm, 0, l137, 0u32, l133)?;
            ops::i32_store(vm, 0, l137, 4u32, l134)?;
            ops::i32_store(vm, 0, l137, 8u32, l136)?;
            l138 = l137;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l138));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l1, l16, l94, l96, host)?;
    l139 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l139, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l139, 4u32)?;
    'blk_26: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l140 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l141 = s_i32_0;
            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
            ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
            l142 = l141;
            s_i32_0 = ops::i32_load(vm, 0, l139, 8u32)?;
            l143 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l144 = s_i32_0;
            ops::i32_store(vm, 0, l144, 0u32, l140)?;
            ops::i32_store(vm, 0, l144, 4u32, l142)?;
            ops::i32_store(vm, 0, l144, 8u32, l143)?;
            l145 = l144;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l145));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l139, 8u32)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
    l147 = ops::i64_extend_i32_u(s_i32_0);
    'blk_27: {
        if ops::i64_ge_u(l147, 2i64) != 0 {
            l148 = 1114112i64;
            l149 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l150 = s_i32_2;
            ops::i64_store(vm, 0, l150, 0u32, l148)?;
            ops::i64_store(vm, 0, l150, 8u32, l149)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l146, 0i64, l150, host)?;
            l151 = 1116039i64;
            l152 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l153 = s_i32_1;
            ops::i64_store(vm, 0, l153, 0u32, l151)?;
            ops::i64_store(vm, 0, l153, 8u32, l152)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l153, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l154 = 1114112i64;
                    l155 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l156 = s_i32_2;
                    ops::i64_store(vm, 0, l156, 0u32, l154)?;
                    ops::i64_store(vm, 0, l156, 8u32, l155)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l146, ops::i64_sub(l147, 1i64), l156, host)?;
                    l157 = 1116040i64;
                    l158 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l159 = s_i32_1;
                    ops::i64_store(vm, 0, l159, 0u32, l157)?;
                    ops::i64_store(vm, 0, l159, 8u32, l158)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l159, host)?;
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
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l146, host)?;
        }
    }
    l160 = s_i32_0;
    'blk_30: {
        if ops::i32_eqz(l160) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
            l161 = s_i32_0;
            ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
            ops::i32_store(vm, 0, l161, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l161, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l161, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l161, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l161, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l161, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l161, 48u32, 3270532660315384929i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
            l162 = s_i32_1;
            ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
            ops::i32_store(vm, 0, l162, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l162, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l162, 16u32, 8030604369593581911i64)?;
            ops::i32_store8(vm, 0, l162, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l162, 25u32, 114i32)?;
            ops::i32_store8(vm, 0, l162, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l162, 27u32, 109i32)?;
            ops::i32_store8(vm, 0, l162, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l161, l162, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
            l163 = s_i32_1;
            ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
            ops::i32_store(vm, 0, l163, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l163, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l163, 16u32, 3977304304081126440i64)?;
            ops::i64_store(vm, 0, l163, 24u32, 3618977790743031342i64)?;
            ops::i32_store8(vm, 0, l163, 32u32, 56i32)?;
            ops::i32_store8(vm, 0, l163, 33u32, 41i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l163, host)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l146, host)?;
    l164 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l164, 4u32)?;
    'blk_31: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l165 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
            ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
            l167 = l166;
            s_i32_0 = ops::i32_load(vm, 0, l164, 8u32)?;
            l168 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l169 = s_i32_0;
            ops::i32_store(vm, 0, l169, 0u32, l165)?;
            ops::i32_store(vm, 0, l169, 4u32, l167)?;
            ops::i32_store(vm, 0, l169, 8u32, l168)?;
            l170 = l169;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l170));
        } else {
        }
    }
    l171 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l164, 8u32)?;
    l172 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l173 = s_i32_0;
    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
    l174 = l173;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l175 = s_i32_0;
    ops::i32_store(vm, 0, l175, 0u32, l171)?;
    ops::i32_store(vm, 0, l175, 4u32, l172)?;
    ops::i32_store(vm, 0, l175, 8u32, l174)?;
    l176 = l175;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l176));
    }

    #[inline(never)]
    pub fn f_42491ba67e87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_42491ba67e87_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_32ab3a3df080(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 6i64, host)?;
    l2 = s_i32_0;
    l3 = 1116051i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l5, host)?;
    l6 = 1114729i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l9 = s_i32_0;
    l10 = 1114315i64;
    l11 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_1;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l12, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l13 = 1114367i64;
            l14 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l15, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l16 = 1114728i64;
                    l17 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_1;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l18, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l19 = 1114367i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l21, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l9, host)?;
    l22 = 1114712i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l24, host)?;
    l25 = 1114730i64;
    l26 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_1;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l27, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l28 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l29 = s_i32_1;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l29, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l29, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l29, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l29, 19u32, 188i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l29, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l30 = l0;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l30)?;
            ops::i32_store8(vm, 0, l36, 4u32, l31)?;
            ops::i32_store(vm, 0, l36, 8u32, l33)?;
            ops::i32_store(vm, 0, l36, 12u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l38, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l38, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l38, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l38, 19u32, 134i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l38, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l39 = l0;
            l40 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 7954874407375302472i64)?;
            ops::i64_store(vm, 0, l43, 24u32, 3539938451365586281i64)?;
            ops::i64_store(vm, 0, l43, 32u32, 7306087014279492409i64)?;
            ops::i32_store8(vm, 0, l43, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l43, 41u32, 113i32)?;
            ops::i32_store8(vm, 0, l43, 42u32, 117i32)?;
            ops::i32_store8(vm, 0, l43, 43u32, 101i32)?;
            ops::i32_store8(vm, 0, l43, 44u32, 114i32)?;
            ops::i32_store8(vm, 0, l43, 45u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l39)?;
            ops::i32_store8(vm, 0, l45, 4u32, l40)?;
            ops::i32_store(vm, 0, l45, 8u32, l42)?;
            ops::i32_store(vm, 0, l45, 12u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    'blk_6: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            l47 = l28;
            l48 = 0i64;
            l49 = 4i64;
            'blk_7: {
                if ops::i64_le_u(l48, l49) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l49, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l50 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l47, l48, l49, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                    s_i32_0 = l52;
                } else {
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                    s_i32_0 = l56;
                }
            }
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    l58 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l59 = s_i32_1;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l59, 16u32, 244i32)?;
                    ops::i32_store8(vm, 0, l59, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l59, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l59, 19u32, 168i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l58, l59, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l60 = s_i32_0;
            'blk_10: {
                if l60 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l28, host)?;
                    l61 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l62 = l0;
                            l63 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            l65 = l64;
                            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                            l66 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, l62)?;
                            ops::i32_store8(vm, 0, l67, 4u32, l63)?;
                            ops::i32_store(vm, 0, l67, 8u32, l65)?;
                            ops::i32_store(vm, 0, l67, 12u32, l66)?;
                            l68 = l67;
                            return Ok(l68);
                        } else {
                        }
                    }
                    l69 = l0;
                    l70 = 2i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 3691035384780955748i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 7286935679126085689i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 8315177770693915250i64)?;
                    ops::i32_store8(vm, 0, l74, 24u32, 112i32)?;
                    ops::i32_store8(vm, 0, l74, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l74, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l74, 27u32, 115i32)?;
                    ops::i32_store8(vm, 0, l74, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l73, l74, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, l69)?;
                    ops::i32_store8(vm, 0, l76, 4u32, l70)?;
                    ops::i32_store(vm, 0, l76, 8u32, l72)?;
                    ops::i32_store(vm, 0, l76, 12u32, l75)?;
                    l77 = l76;
                    return Ok(l77);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l28, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l79 = l0;
            l80 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 3691035384780955748i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l83, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l83, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l83, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l83, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l83, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l83, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l79)?;
            ops::i32_store8(vm, 0, l85, 4u32, l80)?;
            ops::i32_store(vm, 0, l85, 8u32, l82)?;
            ops::i32_store(vm, 0, l85, 12u32, l84)?;
            l86 = l85;
            return Ok(l86);
        } else {
        }
    }
    l87 = l0;
    l88 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
    l89 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
    l91 = l90;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, l87)?;
    ops::i32_store8(vm, 0, l92, 4u32, l88)?;
    ops::i32_store(vm, 0, l92, 8u32, l89)?;
    ops::i32_store(vm, 0, l92, 12u32, l91)?;
    l93 = l92;
    return Ok(l93);
    }

    #[inline(never)]
    pub fn f_5774c63889f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l33, 24u32, 3328782663499858976i64)?;
                    ops::i64_store(vm, 0, l33, 32u32, 2320257821945578542i64)?;
                    ops::i32_store8(vm, 0, l33, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l33, 41u32, 121i32)?;
                    ops::i32_store8(vm, 0, l33, 42u32, 112i32)?;
                    ops::i32_store8(vm, 0, l33, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 2338042638363879456i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l34, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l34, 26u32, 115i32)?;
                    ops::i32_store8(vm, 0, l34, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l34, 28u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l33, l34, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                    l35 = s_i32_1;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 8389754637776527461i64)?;
                    ops::i32_store8(vm, 0, l35, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l35, 25u32, 102i32)?;
                    ops::i32_store8(vm, 0, l35, 26u32, 105i32)?;
                    ops::i32_store8(vm, 0, l35, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l35, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l35, 29u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l35, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l27)?;
                    ops::i32_store(vm, 0, l37, 4u32, l32)?;
                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    return Ok(l38);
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
    l39 = s_i32_0;
    l40 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, l2)) != 0 {
                break 'blk_13;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l41, host)?;
            l42 = s_i32_0;
            'blk_15: {
                if ops::i32_eq(l42, 271i32) != 0 {
                    l13 = ops::i64_add(l13, 1i64);
                    l40 = 1i32;
                    break 'blk_13;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l42, 2239i32) != 0 {
                    l43 = ops::i64_add(l13, 1i64);
                    'blk_17: {
                        if ops::i64_ge_u(l43, l2) != 0 {
                            l44 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            l46 = l45;
                            l47 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, l46)?;
                            ops::i64_store(vm, 0, l48, 8u32, l47)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l50, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l50, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l50, 32u32, 2334382385932429600i64)?;
                            ops::i32_store8(vm, 0, l50, 40u32, 91i32)?;
                            ops::i32_store8(vm, 0, l50, 41u32, 105i32)?;
                            ops::i32_store8(vm, 0, l50, 42u32, 100i32)?;
                            ops::i32_store8(vm, 0, l50, 43u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l51 = s_i32_1;
                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                            ops::i32_store(vm, 0, l51, 4u32, 8i32)?;
                            ops::i32_store(vm, 0, l51, 8u32, 8i32)?;
                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l51, 16u32, 6733555896236471406i64)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l50, l51, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l44)?;
                            ops::i32_store(vm, 0, l53, 4u32, l49)?;
                            ops::i32_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            return Ok(l54);
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l43, s_i32_2, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l55, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l56 = ops::i64_add(l13, 2i64);
                            'blk_19: {
                                if ops::i64_ge_u(l56, l2) != 0 {
                                    l57 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                    l59 = l58;
                                    l60 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store(vm, 0, l61, 0u32, l59)?;
                                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                    l62 = l61;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l63, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l63, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
                                    l64 = s_i32_1;
                                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                    ops::i32_store(vm, 0, l64, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l64, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l64, 16u32, 7152877783871678049i64)?;
                                    ops::i32_store8(vm, 0, l64, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l64, 25u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l64, 26u32, 50i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l64, 27u32, 51i32)?;
                                    ops::i32_store8(vm, 0, l64, 28u32, 57i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l63, l64, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                    l65 = s_i32_1;
                                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                    ops::i32_store(vm, 0, l65, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l65, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l65, 16u32, 2334382385932429600i64)?;
                                    ops::i64_store(vm, 0, l65, 24u32, 7379557481919572315i64)?;
                                    ops::i32_store8(vm, 0, l65, 32u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l65, 33u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l65, 34u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l65, 35u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l65, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l66 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store(vm, 0, l67, 0u32, l57)?;
                                    ops::i32_store(vm, 0, l67, 4u32, l62)?;
                                    ops::i32_store(vm, 0, l67, 8u32, l66)?;
                                    l68 = l67;
                                    return Ok(l68);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l56, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l39, s_i32_1, host)?;
                            l13 = ops::i64_add(l56, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l39, l55, host)?;
                            l13 = ops::i64_add(l43, 1i64);
                        }
                    }
                } else {
                    'blk_20: {
                        if ops::i32_eq(l42, 255i32) != 0 {
                            l69 = ops::i64_add(l13, 1i64);
                            'blk_21: {
                                if ops::i64_ge_u(l69, l2) != 0 {
                                    l70 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                    l72 = l71;
                                    l73 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, l72)?;
                                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                                    l75 = l74;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 51i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                    ops::i32_store(vm, 0, l76, 4u32, 35i32)?;
                                    ops::i32_store(vm, 0, l76, 8u32, 35i32)?;
                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l76, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l76, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l76, 32u32, 6566359738646490729i64)?;
                                    ops::i64_store(vm, 0, l76, 40u32, 7594873770396181609i64)?;
                                    ops::i32_store8(vm, 0, l76, 48u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l76, 49u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l76, 50u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l76, host)?;
                                    l77 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store(vm, 0, l78, 0u32, l70)?;
                                    ops::i32_store(vm, 0, l78, 4u32, l75)?;
                                    ops::i32_store(vm, 0, l78, 8u32, l77)?;
                                    l79 = l78;
                                    return Ok(l79);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l69, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l39, s_i32_1, host)?;
                            l13 = ops::i64_add(l69, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l39, l41, host)?;
                            l13 = ops::i64_add(l13, 1i64);
                        }
                    }
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l39, host)?;
    l80 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l40) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l81 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            l84 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l83)?;
            ops::i64_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 62i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l87, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l87, 24u32, 8101242494742634596i64)?;
            ops::i64_store(vm, 0, l87, 32u32, 3977277031638399348i64)?;
            ops::i64_store(vm, 0, l87, 40u32, 3977277031639297584i64)?;
            ops::i64_store(vm, 0, l87, 48u32, 8389754637776527409i64)?;
            ops::i32_store8(vm, 0, l87, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l87, 57u32, 102i32)?;
            ops::i32_store8(vm, 0, l87, 58u32, 105i32)?;
            ops::i32_store8(vm, 0, l87, 59u32, 101i32)?;
            ops::i32_store8(vm, 0, l87, 60u32, 114i32)?;
            ops::i32_store8(vm, 0, l87, 61u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l87, host)?;
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, l81)?;
            ops::i32_store(vm, 0, l89, 4u32, l86)?;
            ops::i32_store(vm, 0, l89, 8u32, l88)?;
            l90 = l89;
            return Ok(l90);
        } else {
        }
    }
    l91 = 0i32;
    l92 = l80;
    vm.deduct_1(host)?;
    l93 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
    l97 = l96;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, l91)?;
    ops::i32_store(vm, 0, l98, 4u32, l95)?;
    ops::i32_store(vm, 0, l98, 8u32, l97)?;
    l99 = l98;
    return Ok(l99);
    }

    #[inline(never)]
    pub fn f_3313d7da4aa5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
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
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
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
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l16, 517i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l16, 518i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            l18 = 0i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            l22 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l17)?;
            ops::i32_store(vm, 0, l27, 4u32, l24)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l16, 203i32) != 0 {
            l29 = ops::i64_add(l1, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l29, l2)) != 0 {
                        break 'blk_5;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l29, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 204i32) != 0 {
                            l30 = 0i32;
                            l31 = 0i64;
                            l32 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            l34 = l33;
                            l35 = ops::i64_add(l29, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store(vm, 0, l36, 0u32, l34)?;
                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                            l37 = l36;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            l39 = l38;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store(vm, 0, l40, 0u32, l30)?;
                            ops::i32_store(vm, 0, l40, 4u32, l37)?;
                            ops::i32_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            return Ok(l41);
                        } else {
                        }
                    }
                    l29 = ops::i64_add(l29, 1i64);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l42 = 2i32;
            l43 = 0i64;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            l47 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l50, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l50, 24u32, 3329057541406802976i64)?;
            ops::i64_store(vm, 0, l50, 32u32, 2320532699852522542i64)?;
            ops::i64_store(vm, 0, l50, 40u32, 7214900135215393122i64)?;
            ops::i64_store(vm, 0, l50, 48u32, 7881706605830567009i64)?;
            ops::i32_store8(vm, 0, l50, 56u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l50, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l42)?;
            ops::i32_store(vm, 0, l52, 4u32, l49)?;
            ops::i32_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    l54 = 0i32;
    l55 = 0i32;
    vm.deduct_1(host)?;
    'blk_8: {
        if ops::i32_eq(l16, 260i32) != 0 {
            l54 = 260i32;
            l55 = 261i32;
        } else {
            'blk_9: {
                if ops::i32_eq(l16, 6i32) != 0 {
                    l54 = 6i32;
                    l55 = 7i32;
                } else {
                    'blk_10: {
                        if ops::i32_eq(l16, 310i32) != 0 {
                            l54 = 310i32;
                            l55 = 311i32;
                        } else {
                            'blk_11: {
                                if ops::i32_eq(l16, 559i32) != 0 {
                                    l54 = 559i32;
                                    l55 = 560i32;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l16, 2215i32) != 0 {
                                            l54 = 2215i32;
                                            l55 = 2216i32;
                                        } else {
                                            'blk_13: {
                                                if ops::i32_eq(l16, 511i32) != 0 {
                                                    l54 = 511i32;
                                                    l55 = 512i32;
                                                } else {
                                                    'blk_14: {
                                                        if ops::i32_eq(l16, 390i32) != 0 {
                                                            l54 = 390i32;
                                                            l55 = 391i32;
                                                        } else {
                                                            'blk_15: {
                                                                if ops::i32_eq(l16, 393i32) != 0 {
                                                                    l54 = 393i32;
                                                                    l55 = 394i32;
                                                                } else {
                                                                    'blk_16: {
                                                                        if ops::i32_eq(l16, 395i32) != 0 {
                                                                            l54 = 395i32;
                                                                            l55 = 396i32;
                                                                        } else {
                                                                            l56 = 1i32;
                                                                            l57 = 0i64;
                                                                            l58 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l59 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                                                                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                                                            l60 = l59;
                                                                            l61 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l62 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l62, 0u32, l60)?;
                                                                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                                                            l63 = l62;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l64 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                                                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                                                            l65 = l64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                            l66 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l66, 0u32, l56)?;
                                                                            ops::i32_store(vm, 0, l66, 4u32, l63)?;
                                                                            ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                                                            l67 = l66;
                                                                            return Ok(l67);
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
    l68 = 1i64;
    l69 = ops::i64_add(l1, 1i64);
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l69, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l68, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l69, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l70 = s_i32_0;
            'blk_20: {
                if ops::i32_eq(l70, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l70, 2239i32);
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l71 = ops::i64_add(l69, 1i64);
                    'blk_22: {
                        if ops::i32_eq(l70, 2239i32) != 0 {
                            'blk_23: {
                                if ops::i64_lt_u(l71, l2) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l71, s_i32_2, host)?;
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
                            l69 = ops::i64_add(l69, 3i64);
                        } else {
                            l69 = ops::i64_add(l69, 2i64);
                        }
                    }
                    'blk_25: {
                        if ops::i64_gt_u(l69, l2) != 0 {
                            l72 = 2i32;
                            l73 = 0i64;
                            l74 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            l77 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 35i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 35i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l80, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l80, 24u32, 2334395545444115744i64)?;
                            ops::i64_store(vm, 0, l80, 32u32, 7358993273063698025i64)?;
                            ops::i64_store(vm, 0, l80, 40u32, 7022836284501352818i64)?;
                            ops::i32_store8(vm, 0, l80, 48u32, 108i32)?;
                            ops::i32_store8(vm, 0, l80, 49u32, 117i32)?;
                            ops::i32_store8(vm, 0, l80, 50u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l80, host)?;
                            l81 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l82 = s_i32_0;
                            ops::i32_store(vm, 0, l82, 0u32, l72)?;
                            ops::i32_store(vm, 0, l82, 4u32, l79)?;
                            ops::i32_store(vm, 0, l82, 8u32, l81)?;
                            l83 = l82;
                            return Ok(l83);
                        } else {
                        }
                    }
                } else {
                    'blk_26: {
                        if ops::i32_eq(l70, 260i32) != 0 {
                            'blk_27: {
                                if ops::i32_eq(l54, 260i32) != 0 {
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
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                    ops::i32_store(vm, 0, l92, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l92, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l92, 16u32, 7309449274987998805i64)?;
                                    ops::i64_store(vm, 0, l92, 24u32, 3474019277248667748i64)?;
                                    ops::i64_store(vm, 0, l92, 32u32, 2334382385932429600i64)?;
                                    ops::i32_store8(vm, 0, l92, 40u32, 108i32)?;
                                    ops::i32_store8(vm, 0, l92, 41u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l92, 42u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l92, 43u32, 101i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l93 = s_i32_1;
                                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                                    ops::i32_store(vm, 0, l93, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l93, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l93, 16u32, 8461244959900328306i64)?;
                                    ops::i32_store8(vm, 0, l93, 24u32, 101i32)?;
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
                            l97 = ops::i64_add(l69, 1i64);
                            l98 = 0i32;
                            'blk_28: {
                                'blk_29: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l97, l2)) != 0 {
                                        break 'blk_28;
                                    }
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l97, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l99 = s_i32_0;
                                    'blk_30: {
                                        if ops::i32_eq(l99, 255i32) != 0 {
                                            l97 = ops::i64_add(l97, 2i64);
                                        } else {
                                            'blk_31: {
                                                if ops::i32_eq(l99, 261i32) != 0 {
                                                    l97 = ops::i64_add(l97, 1i64);
                                                    l98 = 1i32;
                                                    break 'blk_28;
                                                } else {
                                                    l97 = ops::i64_add(l97, 1i64);
                                                }
                                            }
                                        }
                                    }
                                    continue 'blk_29;
                                    break 'blk_29;
                                }
                            }
                            'blk_32: {
                                if ops::i32_eqz(l98) != 0 {
                                    l100 = 2i32;
                                    l101 = 0i64;
                                    l102 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                                    l104 = l103;
                                    l105 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store(vm, 0, l106, 0u32, l104)?;
                                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                                    l107 = l106;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                    ops::i32_store(vm, 0, l108, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l108, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l108, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l108, 24u32, 2334102057711398432i64)?;
                                    ops::i64_store(vm, 0, l108, 32u32, 3327650184000725828i64)?;
                                    ops::i32_store8(vm, 0, l108, 40u32, 68i32)?;
                                    ops::i32_store8(vm, 0, l108, 41u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l108, 42u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l108, 43u32, 50i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                                    l109 = s_i32_1;
                                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                    ops::i32_store(vm, 0, l109, 4u32, 10i32)?;
                                    ops::i32_store(vm, 0, l109, 8u32, 10i32)?;
                                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l109, 16u32, 8243122689105998134i64)?;
                                    ops::i32_store8(vm, 0, l109, 24u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l109, 25u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l108, l109, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l110 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l111 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l111, 0u32, l100)?;
                                    ops::i32_store(vm, 0, l111, 4u32, l107)?;
                                    ops::i32_store(vm, 0, l111, 8u32, l110)?;
                                    l112 = l111;
                                    return Ok(l112);
                                } else {
                                }
                            }
                            l69 = l97;
                        } else {
                            'blk_33: {
                                if ops::i32_eq(l70, l54) != 0 {
                                    l68 = ops::i64_add(l68, 1i64);
                                } else {
                                    'blk_34: {
                                        if ops::i32_eq(l70, l55) != 0 {
                                            l68 = ops::i64_sub(l68, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l69 = ops::i64_add(l69, 1i64);
                        }
                    }
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_35: {
        if ops::i64_gt_u(l68, 0i64) != 0 {
            l113 = 2i32;
            l114 = 0i64;
            l115 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i64_store(vm, 0, l116, 0u32, l114)?;
            ops::i64_store(vm, 0, l116, 8u32, l115)?;
            l117 = l116;
            l118 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, l117)?;
            ops::i64_store(vm, 0, l119, 8u32, l118)?;
            l120 = l119;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l121, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l121, 24u32, 2334102027345487392i64)?;
            ops::i64_store(vm, 0, l121, 32u32, 8026294581038178678i64)?;
            ops::i32_store8(vm, 0, l121, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l121, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l121, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l121, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l121, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l121, 45u32, 101i32)?;
            ops::i32_store8(vm, 0, l121, 46u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l121, host)?;
            l122 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l123 = s_i32_0;
            ops::i32_store(vm, 0, l123, 0u32, l113)?;
            ops::i32_store(vm, 0, l123, 4u32, l120)?;
            ops::i32_store(vm, 0, l123, 8u32, l122)?;
            l124 = l123;
            return Ok(l124);
        } else {
        }
    }
    l125 = 0i32;
    l126 = 0i64;
    l127 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l128 = s_i32_0;
    ops::i64_store(vm, 0, l128, 0u32, l126)?;
    ops::i64_store(vm, 0, l128, 8u32, l127)?;
    l129 = l128;
    l130 = l69;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, l129)?;
    ops::i64_store(vm, 0, l131, 8u32, l130)?;
    l132 = l131;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l133 = s_i32_0;
    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
    l134 = l133;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, l125)?;
    ops::i32_store(vm, 0, l135, 4u32, l132)?;
    ops::i32_store(vm, 0, l135, 8u32, l134)?;
    l136 = l135;
    return Ok(l136);
    }

    #[inline(never)]
    pub fn f_ce19de1e72dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l59: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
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
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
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
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 3611996045403299955i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 3611996045634844725i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 7881706585693632821i64)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l33, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l33, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l33, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 7308895112555032419i64)?;
            ops::i32_store8(vm, 0, l34, 24u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l34, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l27)?;
            ops::i32_store8(vm, 0, l36, 4u32, l28)?;
            ops::i32_store(vm, 0, l36, 8u32, l30)?;
            ops::i64_store(vm, 0, l36, 16u32, l31)?;
            ops::i32_store(vm, 0, l36, 24u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l5, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l4, l1, l5, l3, 1i32, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, 0i64, host)?;
    l40 = s_i32_0;
    l41 = l40;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
            l42 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l38, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l43 = l4;
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    l47 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l48 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l48, 16u32, 8746398594471190892i64)?;
                    ops::i64_store(vm, 0, l48, 24u32, 7310021098310300192i64)?;
                    ops::i32_store8(vm, 0, l48, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l48, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l48, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l48, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l49 = s_i32_1;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 6566359772972345715i64)?;
                    ops::i32_store8(vm, 0, l49, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l49, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l49, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l49, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l49, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l49, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
                    l50 = s_i32_1;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 7887324063362735463i64)?;
                    ops::i32_store8(vm, 0, l50, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l50, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l50, 26u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l50, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l43)?;
                    ops::i32_store8(vm, 0, l52, 4u32, l44)?;
                    ops::i32_store(vm, 0, l52, 8u32, l46)?;
                    ops::i64_store(vm, 0, l52, 16u32, l47)?;
                    ops::i32_store(vm, 0, l52, 24u32, l51)?;
                    l53 = l52;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l54 = s_i32_0;
            l55 = l4;
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            l59 = l2;
            l60 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, l55)?;
            ops::i32_store8(vm, 0, l61, 4u32, l56)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l61, 8u32, l58)?;
            ops::i64_store(vm, 0, l61, 16u32, l59)?;
            ops::i32_store(vm, 0, l61, 24u32, l60)?;
            l62 = l61;
            return Ok(l62);
        }
    }
    l63 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l38, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l64 = l4;
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l69, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l69, 24u32, 3330470413848495136i64)?;
            ops::i64_store(vm, 0, l69, 32u32, 2321945572294214702i64)?;
            ops::i64_store(vm, 0, l69, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l69, 48u32, 114i32)?;
            ops::i32_store8(vm, 0, l69, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l69, 50u32, 105i32)?;
            ops::i32_store8(vm, 0, l69, 51u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l70 = s_i32_1;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l70, 16u32, 7022007265769122848i64)?;
            ops::i32_store8(vm, 0, l70, 24u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l69, l70, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l71 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l64)?;
            ops::i32_store8(vm, 0, l72, 4u32, l65)?;
            ops::i32_store(vm, 0, l72, 8u32, l67)?;
            ops::i64_store(vm, 0, l72, 16u32, l68)?;
            ops::i32_store(vm, 0, l72, 24u32, l71)?;
            l73 = l72;
            return Ok(l73);
        } else {
        }
    }
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, s_i32_3, host)?;
    l74 = 1114371i64;
    l75 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l76 = s_i32_2;
    ops::i64_store(vm, 0, l76, 0u32, l74)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l76, 8u32, l75)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l76, host)?;
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l78 = l4;
            l79 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            l82 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
            l83 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, l78)?;
            ops::i32_store8(vm, 0, l84, 4u32, l79)?;
            ops::i32_store(vm, 0, l84, 8u32, l81)?;
            ops::i64_store(vm, 0, l84, 16u32, l82)?;
            ops::i32_store(vm, 0, l84, 24u32, l83)?;
            l85 = l84;
            return Ok(l85);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 5u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l86 = l4;
            l87 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            l89 = l88;
            l90 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l91, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l91, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l91, 32u32, 7814980523677524083i64)?;
            ops::i64_store(vm, 0, l91, 40u32, 8312273157258944633i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l92 = s_i32_1;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 6998696519749169780i64)?;
            ops::i32_store8(vm, 0, l92, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l92, 25u32, 103i32)?;
            ops::i32_store8(vm, 0, l92, 26u32, 117i32)?;
            ops::i32_store8(vm, 0, l92, 27u32, 109i32)?;
            ops::i32_store8(vm, 0, l92, 28u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l91, l92, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 8245922028362691694i64)?;
            ops::i64_store(vm, 0, l93, 24u32, 4122256148613308517i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l93, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l94 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, l86)?;
            ops::i32_store8(vm, 0, l95, 4u32, l87)?;
            ops::i32_store(vm, 0, l95, 8u32, l89)?;
            ops::i64_store(vm, 0, l95, 16u32, l90)?;
            ops::i32_store(vm, 0, l95, 24u32, l94)?;
            l96 = l95;
            return Ok(l96);
        } else {
        }
    }
    l97 = ops::i64_add(l5, 1i64);
    l98 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l63, 4u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l63, ops::i64_sub(ops::i64_extend_i32_u(s_i32_1), 1i64), s_i32_2, host)?;
            l99 = s_i32_0;
            l100 = 10i64;
            l101 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_2;
            ops::i64_store(vm, 0, l102, 0u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, l99, l102, host)?;
            l103 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l103, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l104 = l4;
                    vm.deduct_1(host)?;
                    l105 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    l107 = l106;
                    l108 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l103, 8u32)?;
                    l109 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, l104)?;
                    ops::i32_store8(vm, 0, l110, 4u32, l105)?;
                    ops::i32_store(vm, 0, l110, 8u32, l107)?;
                    ops::i64_store(vm, 0, l110, 16u32, l108)?;
                    ops::i32_store(vm, 0, l110, 24u32, l109)?;
                    l111 = l110;
                    return Ok(l111);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l103, 5u32)?;
            l98 = s_i32_0;
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l112 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l112, l63, host)?;
    'blk_12: {
        if ops::i32_eqz(l98) != 0 {
            l113 = 10i64;
            l114 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_1;
            ops::i64_store(vm, 0, l115, 0u32, l113)?;
            ops::i64_store(vm, 0, l115, 8u32, l114)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l112, l115, host)?;
        } else {
        }
    }
    l116 = l4;
    l117 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l112, host)?;
    l118 = s_i32_0;
    l119 = l97;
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
    return Ok(l123);
    }

    #[inline(never)]
    pub fn f_290e9762e6bd_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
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
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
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
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 48i32, host)?;
                    l14 = s_i32_3;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l14, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l14, 24u32, 8243124909658808421i64)?;
                    ops::i64_store(vm, 0, l14, 32u32, 8391736016636110196i64)?;
                    ops::i64_store(vm, 0, l14, 40u32, 7142834830620061289i64)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 30i32, host)?;
                    l15 = s_i32_4;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l15, 16u32, 8462094514329837928i64)?;
                    ops::i32_store8(vm, 0, l15, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l15, 25u32, 100i32)?;
                    ops::i32_store8(vm, 0, l15, 26u32, 32i32)?;
                    ops::i32_store8(vm, 0, l15, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l15, 28u32, 110i32)?;
                    ops::i32_store8(vm, 0, l15, 29u32, 32i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l15, host)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 37i32, host)?;
                    l16 = s_i32_4;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l16, 16u32, 7431059667674167635i64)?;
                    ops::i64_store(vm, 0, l16, 24u32, 7020675452145525106i64)?;
                    ops::i32_store8(vm, 0, l16, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l16, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l16, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l16, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l16, 36u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_3, l16, host)?;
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
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_3 = ops::i32_load(vm, 0, l17, 8u32)?;
                            let __t4 = l7;
                            let __t5 = l8;
                            let __t6 = l10;
                            let __t7 = s_i32_3;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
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
            l18 = s_i32_0;
            'blk_8: {
                if ops::i32_eq(l18, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l18, 2239i32);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l7, l1, l18, l10, l12, l8, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l20 = l19;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l19, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l19, 16u32)?;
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
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l21, 8u32)?;
                    let __t8 = l7;
                    let __t9 = l8;
                    let __t10 = l10;
                    let __t11 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t8, __t9, __t10, __t11);
                } else {
                }
            }
            l22 = 1114347i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l25, 8u32)?;
                    let __t12 = l7;
                    let __t13 = l8;
                    let __t14 = l10;
                    let __t15 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t12, __t13, __t14, __t15);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l26 = 1114348i64;
                    l27 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l28 = s_i32_4;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_290e9762e6bd(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l28, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l29 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l30 = l29;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l29, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l29, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l31 = 1114653i64;
            l32 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l33 = s_i32_2;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l33, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l34, 8u32)?;
                    let __t16 = l7;
                    let __t17 = l8;
                    let __t18 = l10;
                    let __t19 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l35 = 1114654i64;
                    l36 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l37 = s_i32_4;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_290e9762e6bd(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l37, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l39 = l38;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l39));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l38, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l38, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_19: {
                if ops::i32_eq(l18, 270i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 18usize, l7, l1, l10, l12, l5, l8, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l41 = l40;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l41));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l42 = 1114380i64;
            l43 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l44 = s_i32_2;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l44, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l45, 8u32)?;
                    let __t20 = l7;
                    let __t21 = l8;
                    let __t22 = l10;
                    let __t23 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t20, __t21, __t22, __t23);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 5u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 19usize, l7, l1, l10, l12, l5, l8, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l47 = l46;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l47));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l46, 12u32)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l46, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l48 = 1114368i64;
            l49 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l50 = s_i32_2;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l13, l50, host)?;
            l51 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l51, 8u32)?;
                    let __t24 = l7;
                    let __t25 = l8;
                    let __t26 = l10;
                    let __t27 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t24, __t25, __t26, __t27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 5u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 20usize, l7, l1, l13, l10, l8, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l53 = l52;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l52, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l52, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l7, l13, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l54, 8u32)?;
                    let __t28 = l7;
                    let __t29 = l8;
                    let __t30 = l10;
                    let __t31 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t28, __t29, __t30, __t31);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 5u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 22usize, l7, l1, l10, l8, 0i32, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_3 = ops::i32_load(vm, 0, l55, 24u32)?;
                            let __t32 = l7;
                            let __t33 = l8;
                            let __t34 = l10;
                            let __t35 = s_i32_3;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t32, __t33, __t34, __t35);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, s_i32_0, 0i64, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                    'blk_30: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                            l57 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l57, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l55, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_31: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l57, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l55, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                            l58 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l55, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l55, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l18, 260i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_33: {
                        if ops::i32_eq(l18, 6i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l18, 203i32);
                        }
                    }
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l1, l10, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                    'blk_35: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                            l60 = s_i32_0;
                            l61 = l1;
                            l62 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                            l63 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l62, l63) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l63, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l64 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 25usize, l61, l62, l63, host)?;
                                    l65 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                                    ops::i32_store(vm, 0, l66, 4u32, l65)?;
                                    s_i32_0 = l66;
                                } else {
                                    l67 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                                    l69 = l68;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l67)?;
                                    ops::i32_store(vm, 0, l70, 4u32, l69)?;
                                    s_i32_0 = l70;
                                }
                            }
                            l71 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                                    l72 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l72, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                            l10 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                            'blk_39: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
                                    l73 = s_i32_0;
                                    let __t36 = l7;
                                    let __t37 = l8;
                                    let __t38 = l10;
                                    let __t39 = l73;
                                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t36, __t37, __t38, __t39);
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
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
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 52i32, host)?;
            l74 = s_i32_3;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l74, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l74, 24u32, 2320817473364116512i64)?;
            ops::i64_store(vm, 0, l74, 32u32, 3761948674454745711i64)?;
            ops::i64_store(vm, 0, l74, 40u32, 2334395605573640241i64)?;
            ops::i32_store8(vm, 0, l74, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l74, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l74, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l74, 51u32, 116i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 30i32, host)?;
            l75 = s_i32_4;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l75, 16u32, 7955925892426787169i64)?;
            ops::i32_store8(vm, 0, l75, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l75, 25u32, 68i32)?;
            ops::i32_store8(vm, 0, l75, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l75, 27u32, 32i32)?;
            ops::i32_store8(vm, 0, l75, 28u32, 100i32)?;
            ops::i32_store8(vm, 0, l75, 29u32, 111i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l74, l75, host)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 22i32, host)?;
            l76 = s_i32_4;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l76, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l76, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l76, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l76, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l76, 20u32, 110i32)?;
            ops::i32_store8(vm, 0, l76, 21u32, 116i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_3, l76, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
            let __t40 = l7;
            let __t41 = l8;
            let __t42 = l10;
            let __t43 = s_i32_3;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t40, __t41, __t42, __t43);
        } else {
        }
    }
    l77 = l7;
    l78 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l9, host)?;
    l79 = s_i32_0;
    l80 = l8;
    l81 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    l83 = l82;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, l77)?;
    ops::i32_store8(vm, 0, l84, 4u32, l78)?;
    ops::i32_store(vm, 0, l84, 8u32, l79)?;
    ops::i32_store(vm, 0, l84, 12u32, l80)?;
    ops::i64_store(vm, 0, l84, 16u32, l81)?;
    ops::i32_store(vm, 0, l84, 24u32, l83)?;
    l85 = l84;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
    }

    #[inline(never)]
    pub fn f_290e9762e6bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_290e9762e6bd_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0a2ad6b6e83d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l33, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l33, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l33, 32u32, 4708267568373264999i64)?;
                    ops::i32_store8(vm, 0, l33, 40u32, 83i32)?;
                    ops::i32_store8(vm, 0, l33, 41u32, 77i32)?;
                    ops::i32_store8(vm, 0, l33, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l33, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 7526395108282430574i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l34, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l34, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l34, 27u32, 104i32)?;
                    ops::i32_store8(vm, 0, l34, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l34, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l34, 30u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l33, l34, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l12 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l39 = l12;
                    l40 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l40)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l44 = l12;
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l46, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l46, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l46, 32u32, 7598807740088020512i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l47 = s_i32_1;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l47, 16u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l47, 24u32, 100i32)?;
                    ops::i32_store8(vm, 0, l47, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l47, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l47, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l47, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l46, l47, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l48 = s_i32_1;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l48, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l48, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, l44)?;
                    ops::i32_store8(vm, 0, l50, 4u32, l45)?;
                    ops::i32_store(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l51));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l27 = s_i32_0;
        } else {
            l52 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l53 = s_i32_2;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l53, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l53, 16u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l25, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l55 = l12;
                    l56 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                    l57 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, l55)?;
                    ops::i32_store8(vm, 0, l58, 4u32, l56)?;
                    ops::i32_store(vm, 0, l58, 8u32, l57)?;
                    l59 = l58;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l59));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
            l27 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l27, l3, host)?;
    l60 = s_i32_0;
    let __t0 = l12;
    let __t1 = l60;
    let __t2 = l3;
    let __t3 = l29;
    let __t4 = l30;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_0a2ad6b6e83d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0a2ad6b6e83d_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_445379840fd2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 2334111957543710293i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 7594873770396181609i64)?;
                    ops::i64_store(vm, 0, l37, 32u32, 8243107278864020069i64)?;
                    ops::i32_store8(vm, 0, l37, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l37, 41u32, 110i32)?;
                    ops::i32_store8(vm, 0, l37, 42u32, 99i32)?;
                    ops::i32_store8(vm, 0, l37, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 31i32, host)?;
                    l38 = s_i32_1;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l38, 16u32, 7214875747300567328i64)?;
                    ops::i32_store8(vm, 0, l38, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l38, 25u32, 99i32)?;
                    ops::i32_store8(vm, 0, l38, 26u32, 117i32)?;
                    ops::i32_store8(vm, 0, l38, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l38, 28u32, 101i32)?;
                    ops::i32_store8(vm, 0, l38, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l38, 30u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l37, l38, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l32)?;
                    ops::i32_store8(vm, 0, l40, 4u32, l33)?;
                    ops::i32_store(vm, 0, l40, 8u32, l35)?;
                    ops::i64_store(vm, 0, l40, 16u32, l36)?;
                    ops::i32_store(vm, 0, l40, 24u32, l39)?;
                    s_i32_0 = l40;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l41 = s_i32_0;
            l42 = l0;
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            l46 = l2;
            l47 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l42)?;
            ops::i32_store8(vm, 0, l48, 4u32, l43)?;
            ops::i32_store(vm, 0, l48, 8u32, l45)?;
            ops::i64_store(vm, 0, l48, 16u32, l46)?;
            ops::i32_store(vm, 0, l48, 24u32, l47)?;
            s_i32_0 = l48;
        }
    }
    l49 = s_i32_0;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_6608cb4c560c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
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
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 48i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7954891196368708946i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 8295751938406113652i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 7599104626777945189i64)?;
            ops::i64_store(vm, 0, l13, 40u32, 7152877709699540338i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 29i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 7152892884083094304i64)?;
            ops::i32_store8(vm, 0, l14, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l14, 25u32, 51i32)?;
            ops::i32_store8(vm, 0, l14, 26u32, 49i32)?;
            ops::i32_store8(vm, 0, l14, 27u32, 49i32)?;
            ops::i32_store8(vm, 0, l14, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 8007502892198620251i64)?;
            ops::i32_store8(vm, 0, l15, 24u32, 112i32)?;
            ops::i32_store8(vm, 0, l15, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l15, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l15, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l15, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l15, 29u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l8)?;
            ops::i32_store8(vm, 0, l17, 4u32, l9)?;
            ops::i32_store(vm, 0, l17, 8u32, l11)?;
            ops::i64_store(vm, 0, l17, 16u32, l12)?;
            ops::i32_store(vm, 0, l17, 24u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l7, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l20 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l21 = l6;
                    l22 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    l25 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l26, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l26, 24u32, 6734134239452405860i64)?;
                    ops::i64_store(vm, 0, l26, 32u32, 8246202458560162080i64)?;
                    ops::i32_store8(vm, 0, l26, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l26, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l26, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l26, 43u32, 110i32)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 26i32, host)?;
                    l27 = s_i32_1;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l27, 16u32, 8295751938406113652i64)?;
                    ops::i32_store8(vm, 0, l27, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l27, 25u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l26, l27, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l21)?;
                    ops::i32_store8(vm, 0, l29, 4u32, l22)?;
                    ops::i32_store(vm, 0, l29, 8u32, l24)?;
                    ops::i64_store(vm, 0, l29, 16u32, l25)?;
                    ops::i32_store(vm, 0, l29, 24u32, l28)?;
                    l30 = l29;
                    return Ok(l30);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                    l31 = s_i32_0;
                    l32 = l6;
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    l36 = l2;
                    l37 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l32)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l33)?;
                    ops::i32_store(vm, 0, l38, 8u32, l35)?;
                    ops::i64_store(vm, 0, l38, 16u32, l36)?;
                    ops::i32_store(vm, 0, l38, 24u32, l37)?;
                    l39 = l38;
                    return Ok(l39);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l40 = s_i64_0;
    l41 = ops::i64_sub(l40, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
    vm.deduct_1(host)?;
    l42 = s_i64_0;
    'blk_5: {
        if ops::i64_lt_u(l42, l41) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l42, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 6i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                    l44 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l44, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l42 = s_i64_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            l45 = l6;
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            l48 = l47;
                            l49 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l50, 16u32, 7308623593077498189i64)?;
                            ops::i64_store(vm, 0, l50, 24u32, 7526754601088589924i64)?;
                            ops::i64_store(vm, 0, l50, 32u32, 8246202458560162080i64)?;
                            ops::i32_store8(vm, 0, l50, 40u32, 101i32)?;
                            ops::i32_store8(vm, 0, l50, 41u32, 115i32)?;
                            ops::i32_store8(vm, 0, l50, 42u32, 101i32)?;
                            ops::i32_store8(vm, 0, l50, 43u32, 110i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 31i32, host)?;
                            l51 = s_i32_1;
                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                            ops::i32_store(vm, 0, l51, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l51, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l51, 16u32, 8295751938406113652i64)?;
                            ops::i32_store8(vm, 0, l51, 24u32, 101i32)?;
                            ops::i32_store8(vm, 0, l51, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l51, 26u32, 32i32)?;
                            ops::i32_store8(vm, 0, l51, 27u32, 108i32)?;
                            ops::i32_store8(vm, 0, l51, 28u32, 105i32)?;
                            ops::i32_store8(vm, 0, l51, 29u32, 115i32)?;
                            ops::i32_store8(vm, 0, l51, 30u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l50, l51, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l53, 4u32, l46)?;
                            ops::i32_store(vm, 0, l53, 8u32, l48)?;
                            ops::i64_store(vm, 0, l53, 16u32, l49)?;
                            ops::i32_store(vm, 0, l53, 24u32, l52)?;
                            l54 = l53;
                            return Ok(l54);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                            l55 = s_i32_0;
                            l56 = l6;
                            l57 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            l59 = l58;
                            l60 = l2;
                            l61 = l55;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, l56)?;
                            ops::i32_store8(vm, 0, l62, 4u32, l57)?;
                            ops::i32_store(vm, 0, l62, 8u32, l59)?;
                            ops::i64_store(vm, 0, l62, 16u32, l60)?;
                            ops::i32_store(vm, 0, l62, 24u32, l61)?;
                            l63 = l62;
                            return Ok(l63);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
        }
    }
    'blk_9: {
        if ops::i64_ge_u(l42, l41) != 0 {
            l64 = l6;
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l69, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l69, 24u32, 2338615488418245733i64)?;
            ops::i64_store(vm, 0, l69, 32u32, 7575157263497262171i64)?;
            ops::i64_store(vm, 0, l69, 40u32, 8315178114073370734i64)?;
            ops::i32_store8(vm, 0, l69, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l69, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l69, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l69, 51u32, 97i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 29i32, host)?;
            l70 = s_i32_1;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l70, 16u32, 8387236464176359796i64)?;
            ops::i32_store8(vm, 0, l70, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l70, 25u32, 108i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l70, 26u32, 105i32)?;
            ops::i32_store8(vm, 0, l70, 27u32, 115i32)?;
            ops::i32_store8(vm, 0, l70, 28u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l70, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l71 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l64)?;
            ops::i32_store8(vm, 0, l72, 4u32, l65)?;
            ops::i32_store(vm, 0, l72, 8u32, l67)?;
            ops::i64_store(vm, 0, l72, 16u32, l68)?;
            ops::i32_store(vm, 0, l72, 24u32, l71)?;
            l73 = l72;
            return Ok(l73);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l42, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            l74 = 1i64;
            l42 = ops::i64_add(l42, 1i64);
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    'blk_13: {
                        if ops::i64_lt_u(l42, l41) != 0 {
                            s_i32_0 = ops::i64_gt_u(l74, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l42, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l75 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l75, 255i32) != 0 {
                            l42 = ops::i64_add(l42, 2i64);
                        } else {
                            'blk_15: {
                                if ops::i32_eq(l75, 262i32) != 0 {
                                    l74 = ops::i64_add(l74, 1i64);
                                } else {
                                    'blk_16: {
                                        if ops::i32_eq(l75, 263i32) != 0 {
                                            l74 = ops::i64_sub(l74, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l42 = ops::i64_add(l42, 1i64);
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
            l42 = ops::i64_add(l42, 1i64);
        }
    }
    l76 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l77 = l78;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l42, l41)) != 0 {
                break 'blk_17;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l42, host)?;
            l42 = s_i64_0;
            'blk_19: {
                if ops::i64_ge_u(l42, l41) != 0 {
                    break 'blk_17;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l42, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 312i32) != 0 {
                    l42 = ops::i64_add(l42, 1i64);
                    continue 'blk_18;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l1, l42, l4, l5, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = l79;
                    return Ok(l80);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l79, 16u32)?;
            l42 = s_i64_0;
            'blk_22: {
                if l5 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l81 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                    'blk_23: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                            l82 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l82, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_24: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l83 = l6;
                                    l84 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                                    l85 = s_i32_0;
                                    l86 = l40;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                    l88 = l87;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, l83)?;
                                    ops::i32_store8(vm, 0, l89, 4u32, l84)?;
                                    ops::i32_store(vm, 0, l89, 8u32, l85)?;
                                    ops::i64_store(vm, 0, l89, 16u32, l86)?;
                                    ops::i32_store(vm, 0, l89, 24u32, l88)?;
                                    l90 = l89;
                                    return Ok(l90);
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                            l91 = s_i32_0;
                        }
                    }
                } else {
                    l92 = l6;
                    l93 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                    l94 = s_i32_0;
                    l95 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    l97 = l96;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l92)?;
                    ops::i32_store8(vm, 0, l98, 4u32, l93)?;
                    ops::i32_store(vm, 0, l98, 8u32, l94)?;
                    ops::i64_store(vm, 0, l98, 16u32, l95)?;
                    ops::i32_store(vm, 0, l98, 24u32, l97)?;
                    l99 = l98;
                    return Ok(l99);
                }
            }
            'blk_25: {
                if ops::i32_eqz(l76) != 0 {
                    l76 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                    l77 = s_i32_0;
                } else {
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_26: {
        if ops::i32_eqz(l5) != 0 {
            s_i32_0 = l76;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l100 = l6;
            l101 = 1i32;
            l102 = l77;
            l103 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l100)?;
            ops::i32_store8(vm, 0, l106, 4u32, l101)?;
            ops::i32_store(vm, 0, l106, 8u32, l102)?;
            ops::i64_store(vm, 0, l106, 16u32, l103)?;
            ops::i32_store(vm, 0, l106, 24u32, l105)?;
            l107 = l106;
            return Ok(l107);
        } else {
        }
    }
    l108 = l6;
    vm.deduct_1(host)?;
    l109 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    l112 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 60i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 44i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 44i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l113, 16u32, 7521983764430352206i64)?;
    ops::i64_store(vm, 0, l113, 24u32, 8246202458559704681i64)?;
    ops::i64_store(vm, 0, l113, 32u32, 7598805623977112421i64)?;
    ops::i64_store(vm, 0, l113, 40u32, 7236850772546186863i64)?;
    ops::i64_store(vm, 0, l113, 48u32, 3684053639442098464i64)?;
    ops::i32_store8(vm, 0, l113, 56u32, 57i32)?;
    ops::i32_store8(vm, 0, l113, 57u32, 55i32)?;
    ops::i32_store8(vm, 0, l113, 58u32, 32i32)?;
    ops::i32_store8(vm, 0, l113, 59u32, 111i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 29i32, host)?;
    l114 = s_i32_1;
    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
    ops::i32_store(vm, 0, l114, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l114, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l114, 16u32, 3546080169821479026i64)?;
    ops::i32_store8(vm, 0, l114, 24u32, 32i32)?;
    ops::i32_store8(vm, 0, l114, 25u32, 108i32)?;
    ops::i32_store8(vm, 0, l114, 26u32, 105i32)?;
    ops::i32_store8(vm, 0, l114, 27u32, 115i32)?;
    ops::i32_store8(vm, 0, l114, 28u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l113, l114, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l115 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, l108)?;
    ops::i32_store8(vm, 0, l116, 4u32, l109)?;
    ops::i32_store(vm, 0, l116, 8u32, l111)?;
    ops::i64_store(vm, 0, l116, 16u32, l112)?;
    ops::i32_store(vm, 0, l116, 24u32, l115)?;
    l117 = l116;
    return Ok(l117);
    }

    #[inline(never)]
    pub fn f_1f4cc8606439(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l50: i64 = 0i64;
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
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 40i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l28, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l28, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l28, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 29i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l29, 16u32, 7021147503595776358i64)?;
                    ops::i32_store8(vm, 0, l29, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l29, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l29, 26u32, 109i32)?;
                    ops::i32_store8(vm, 0, l29, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l29, 28u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l29, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 33i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l30, 16u32, 7020021577745986149i64)?;
                    ops::i64_store(vm, 0, l30, 24u32, 7451613997850060654i64)?;
                    ops::i32_store8(vm, 0, l30, 32u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l30, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l32, 4u32, l23)?;
                    ops::i32_store(vm, 0, l32, 8u32, l25)?;
                    ops::i32_store(vm, 0, l32, 12u32, l26)?;
                    ops::i64_store(vm, 0, l32, 16u32, l27)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l32, 24u32, l31)?;
                    l33 = l32;
                    return Ok(l33);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    l34 = 0i32;
    'blk_7: {
        if ops::i64_lt_u(l7, l3) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l7, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l1, l7, l5, 0i32, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l36 = l6;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l36)?;
            ops::i32_store8(vm, 0, l43, 4u32, l37)?;
            ops::i32_store(vm, 0, l43, 8u32, l39)?;
            ops::i32_store(vm, 0, l43, 12u32, l40)?;
            ops::i64_store(vm, 0, l43, 16u32, l41)?;
            ops::i32_store(vm, 0, l43, 24u32, l42)?;
            l44 = l43;
            return Ok(l44);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l35, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l7 = s_i64_0;
    'blk_10: {
        if l34 != 0 {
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
                    l45 = l6;
                    l46 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    vm.deduct_1(host)?;
                    l49 = l5;
                    l50 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 40i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l51, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l51, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 29i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 8079568156980634995i64)?;
                    ops::i32_store8(vm, 0, l52, 24u32, 97i32)?;
                    ops::i32_store8(vm, 0, l52, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l52, 26u32, 97i32)?;
                    ops::i32_store8(vm, 0, l52, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l52, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l51, l52, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 34i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 7791348753145947508i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 7598543857531711073i64)?;
                    ops::i32_store8(vm, 0, l53, 32u32, 103i32)?;
                    ops::i32_store8(vm, 0, l53, 33u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l53, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l55, 4u32, l46)?;
                    ops::i32_store(vm, 0, l55, 8u32, l48)?;
                    ops::i32_store(vm, 0, l55, 12u32, l49)?;
                    ops::i64_store(vm, 0, l55, 16u32, l50)?;
                    ops::i32_store(vm, 0, l55, 24u32, l54)?;
                    l56 = l55;
                    return Ok(l56);
                } else {
                }
            }
            l7 = ops::i64_add(l7, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l57 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l57, l5, host)?;
    l58 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
    l59 = s_i32_1;
    s_i32_1 = ops::i32_load(vm, 0, l35, 8u32)?;
    l60 = s_i32_1;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l61 = s_i32_1;
    ops::i64_store(vm, 0, l61, 0u32, l58)?;
    ops::i32_store(vm, 0, l61, 8u32, l59)?;
    ops::i32_store(vm, 0, l61, 12u32, l60)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l57, l61, host)?;
    l62 = l6;
    l63 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l57, host)?;
    l66 = s_i32_0;
    l67 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l62)?;
    ops::i32_store8(vm, 0, l70, 4u32, l63)?;
    ops::i32_store(vm, 0, l70, 8u32, l65)?;
    ops::i32_store(vm, 0, l70, 12u32, l66)?;
    ops::i64_store(vm, 0, l70, 16u32, l67)?;
    ops::i32_store(vm, 0, l70, 24u32, l69)?;
    l71 = l70;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_68912650549d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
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
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l10 = s_i32_3;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l10, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l10, 24u32, 2320819672387372064i64)?;
                    ops::i64_store(vm, 0, l10, 32u32, 7152877783871678049i64)?;
                    ops::i64_store(vm, 0, l10, 40u32, 7955925646770844192i64)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l11 = s_i32_4;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 12i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 12i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l11, 16u32, 8458727000962712608i64)?;
                    ops::i32_store8(vm, 0, l11, 24u32, 109i32)?;
                    ops::i32_store8(vm, 0, l11, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l11, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l11, 27u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, l11, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_3, host)?;
                    let __t4 = l0;
                    let __t5 = l5;
                    let __t6 = l3;
                    let __t7 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t4, __t5, __t6, __t7);
                } else {
                }
            }
            l12 = l0;
            l13 = 1i32;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l9, s_i32_2, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l14)?;
            l16 = l15;
            l17 = l5;
            l18 = ops::i64_add(l9, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l12)?;
            ops::i32_store8(vm, 0, l21, 4u32, l13)?;
            ops::i32_store(vm, 0, l21, 8u32, l16)?;
            ops::i32_store(vm, 0, l21, 12u32, l17)?;
            ops::i64_store(vm, 0, l21, 16u32, l18)?;
            ops::i32_store(vm, 0, l21, 24u32, l20)?;
            l22 = l21;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
        } else {
        }
    }
    l23 = l0;
    l24 = 1i32;
    l25 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l26, 16u32, l25)?;
    l27 = l26;
    vm.deduct_1(host)?;
    l28 = l5;
    l29 = ops::i64_add(l6, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, l23)?;
    ops::i32_store8(vm, 0, l32, 4u32, l24)?;
    ops::i32_store(vm, 0, l32, 8u32, l27)?;
    ops::i32_store(vm, 0, l32, 12u32, l28)?;
    ops::i64_store(vm, 0, l32, 16u32, l29)?;
    ops::i32_store(vm, 0, l32, 24u32, l31)?;
    l33 = l32;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
    }

    #[inline(never)]
    pub fn f_68912650549d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_68912650549d_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a50d91e910ff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 3689046655486682213i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 7214877027816972342i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 2987133834760643439i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8391735975095138080i64)?;
            ops::i32_store8(vm, 0, l12, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l12, 25u32, 109i32)?;
            ops::i32_store8(vm, 0, l12, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l12, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l12, 28u32, 99i32)?;
            ops::i32_store8(vm, 0, l12, 29u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 3611996045403713129i64)?;
            ops::i32_store8(vm, 0, l13, 24u32, 51i32)?;
            ops::i32_store8(vm, 0, l13, 25u32, 53i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l13, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l8)?;
            ops::i32_store8(vm, 0, l15, 4u32, l9)?;
            ops::i32_store8(vm, 0, l15, 5u32, l10)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    l17 = 1114654i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l2, l1, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l22 = l2;
            l23 = 0i32;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 3761948674454742117i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 2338610071789379634i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 7594873770396181609i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 7309464668146266725i64)?;
            ops::i32_store8(vm, 0, l26, 24u32, 41i32)?;
            ops::i32_store8(vm, 0, l26, 25u32, 32i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l26, 26u32, 119i32)?;
            ops::i32_store8(vm, 0, l26, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l26, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l26, 29u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l25, l26, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 7166460028377134447i64)?;
            ops::i64_store(vm, 0, l27, 24u32, 2333783937872980328i64)?;
            ops::i32_store8(vm, 0, l27, 32u32, 53i32)?;
            ops::i32_store8(vm, 0, l27, 33u32, 52i32)?;
            ops::i32_store8(vm, 0, l27, 34u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l27, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l22)?;
            ops::i32_store8(vm, 0, l29, 4u32, l23)?;
            ops::i32_store8(vm, 0, l29, 5u32, l24)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    l31 = l2;
    l32 = 1i32;
    l33 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    l35 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, l31)?;
    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
    ops::i32_store8(vm, 0, l36, 5u32, l33)?;
    ops::i32_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_85a867fb57ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l25, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l25, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l25, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l25, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l26, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l26, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l26, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l26, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l26, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l23)?;
            ops::i32_store8(vm, 0, l28, 4u32, l24)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.deduct_1(host)?;
            return Ok(l29);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l30 = l2;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l32, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l32, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l32, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l32, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l33, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l33, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l33, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l33, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l33, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l35 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l35, 0u32, l30)?;
            ops::i32_store8(vm, 0, l35, 4u32, l31)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    l37 = 0i32;
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_2;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l40, host)?;
    l41 = 1114370i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l43, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l37 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    l44 = l1;
    l45 = l3;
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l48, host)?;
    l49 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l49, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l51 = l2;
                    l52 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l54 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l54, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l44 = s_i32_0;
                    l45 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l44, l45, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
            l58 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l45, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l58, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            l59 = s_i32_0;
            l60 = l2;
            l61 = 0i32;
            l62 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l60)?;
            ops::i32_store8(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            return Ok(l64);
        }
    }
    l56 = s_i32_0;
    'blk_12: {
        if l37 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l67, host)?;
                    l68 = 1114371i64;
                    l69 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_1;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l70, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l71 = l2;
                    l72 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l74, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l74, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l74, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l74, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l74, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l75, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l75, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l75, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l75, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l75, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l75, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l75, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l75, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l75, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l75, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l77, 4u32, l72)?;
                    ops::i32_store(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    return Ok(l78);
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
            l79 = l2;
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l81, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l81, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l81, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l81, 40u32, 8243122676036563822i64)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l82 = s_i32_1;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l82, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l82, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l82, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l82, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l82, 28u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l81, l82, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l83, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l83, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l83, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l83, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l79)?;
            ops::i32_store8(vm, 0, l85, 4u32, l80)?;
            ops::i32_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            return Ok(l86);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l87 = 1114112i64;
            l88 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_2;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, 0i64, l89, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l90 = 1114112i64;
            l91 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l92 = s_i32_2;
            ops::i64_store(vm, 0, l92, 0u32, l90)?;
            ops::i64_store(vm, 0, l92, 8u32, l91)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, 0i64, l92, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l93, host)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l95 = l2;
                    l96 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l95)?;
                    ops::i32_store8(vm, 0, l98, 4u32, l96)?;
                    ops::i32_store(vm, 0, l98, 8u32, l97)?;
                    l99 = l98;
                    return Ok(l99);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l100 = s_i32_0;
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l100, 0i64, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l101 = s_i32_0;
                    'blk_20: {
                        if ops::i32_ge_u(l101, 584i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l101, 593i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l101, 610i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l101, 627i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l101, 638i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_25: {
                                                        if ops::i32_eq(l101, 645i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_eq(l101, 646i32);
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
                    l102 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l102) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l100, host)?;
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
                            l56 = l100;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l56, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l2, l56, l103, host)?;
            l104 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l104, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l104, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l105 = l2;
                    l106 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l104, 8u32)?;
                    l107 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, l105)?;
                    ops::i32_store8(vm, 0, l108, 4u32, l106)?;
                    ops::i32_store(vm, 0, l108, 8u32, l107)?;
                    l109 = l108;
                    return Ok(l109);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l104, 8u32)?;
            l56 = s_i32_0;
        } else {
        }
    }
    l110 = l2;
    l111 = 1i32;
    vm.deduct_1(host)?;
    l112 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, l110)?;
    ops::i32_store8(vm, 0, l113, 4u32, l111)?;
    ops::i32_store(vm, 0, l113, 8u32, l112)?;
    l114 = l113;
    return Ok(l114);
    }

    #[inline(never)]
    pub fn f_97a633bf710f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l6, 40u32, 7165055622724282226i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8026294645344791925i64)?;
            ops::i32_store8(vm, 0, l7, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l7, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 28u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 7311705185018847347i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334391151659087203i64)?;
            ops::i32_store8(vm, 0, l8, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l8, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 34u32, 107i32)?;
            ops::i32_store8(vm, 0, l8, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l8, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 37u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store8(vm, 0, l10, 4u32, l5)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_2;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l3, 0i64, l14, host)?;
    l15 = s_i32_0;
    l17 = 1114753i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l19, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l16) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
            l20 = 8589934592i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l22, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l23 = 1114753i64;
            l24 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_2;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l2, l15, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l27 = l2;
                    l28 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    return Ok(l31);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 5u32)?;
            l16 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l16) != 0 {
            l32 = l2;
            vm.deduct_1(host)?;
            l33 = 1i32;
            l34 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l32)?;
            ops::i32_store8(vm, 0, l35, 4u32, l33)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l37 = s_i32_0;
    l38 = 1114753i64;
    l39 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_1;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l37, l40, host)?;
    l41 = l3;
    l42 = 1i64;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l43 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l42, l43) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
            s_i32_0 = ops::i64_le_u(l43, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l44 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l41, l42, l43, host)?;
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
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l52 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l37, l52, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l37, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l53, 0i64, host)?;
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l2, host)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l57 = l2;
                    l58 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l56, 12u32)?;
                    l59 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, l57)?;
                    ops::i32_store8(vm, 0, l60, 4u32, l58)?;
                    ops::i32_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    return Ok(l61);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
            l62 = s_i32_0;
            l63 = 0i64;
            s_i32_1 = ops::i32_load(vm, 0, l62, 4u32)?;
            'blk_11: {
                if ops::i64_lt_u(l63, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l64 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l62, l63, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                    ops::i32_store(vm, 0, l66, 4u32, l65)?;
                    s_i32_0 = l66;
                } else {
                    l67 = 0i32;
                    l68 = 0i64;
                    l69 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l67)?;
                    ops::i32_store(vm, 0, l72, 4u32, l71)?;
                    s_i32_0 = l72;
                }
            }
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                    l74 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l74, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l75 = l2;
                            l76 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 16i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 16i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l77, 16u32, 8026576111581163081i64)?;
                            ops::i64_store(vm, 0, l77, 24u32, 4909051611330737507i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                            l78 = s_i32_1;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l78, 16u32, 7597607967075475555i64)?;
                            ops::i32_store8(vm, 0, l78, 24u32, 110i32)?;
                            ops::i32_store8(vm, 0, l78, 25u32, 32i32)?;
                            ops::i32_store8(vm, 0, l78, 26u32, 101i32)?;
                            ops::i32_store8(vm, 0, l78, 27u32, 120i32)?;
                            ops::i32_store8(vm, 0, l78, 28u32, 99i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l77, l78, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l79 = s_i32_1;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 12i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l79, 16u32, 8386653723096802661i64)?;
                            ops::i32_store8(vm, 0, l79, 24u32, 105i32)?;
                            ops::i32_store8(vm, 0, l79, 25u32, 118i32)?;
                            ops::i32_store8(vm, 0, l79, 26u32, 101i32)?;
                            ops::i32_store8(vm, 0, l79, 27u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                            l80 = s_i32_2;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l80, 16u32, 5989897891209963888i64)?;
                            ops::i32_store8(vm, 0, l80, 24u32, 121i32)?;
                            ops::i32_store8(vm, 0, l80, 25u32, 115i32)?;
                            ops::i32_store8(vm, 0, l80, 26u32, 116i32)?;
                            ops::i32_store8(vm, 0, l80, 27u32, 101i32)?;
                            ops::i32_store8(vm, 0, l80, 28u32, 109i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l79, l80, host)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l81 = s_i32_2;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l81, 16u32, 8295745345496966944i64)?;
                            ops::i32_store8(vm, 0, l81, 24u32, 110i32)?;
                            ops::i32_store8(vm, 0, l81, 25u32, 97i32)?;
                            ops::i32_store8(vm, 0, l81, 26u32, 112i32)?;
                            ops::i32_store8(vm, 0, l81, 27u32, 115i32)?;
                            ops::i32_store8(vm, 0, l81, 28u32, 104i32)?;
                            ops::i32_store8(vm, 0, l81, 29u32, 111i32)?;
                            ops::i32_store8(vm, 0, l81, 30u32, 116i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, l81, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, l75)?;
                            ops::i32_store8(vm, 0, l83, 4u32, l76)?;
                            ops::i32_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            return Ok(l84);
                        } else {
                        }
                    }
                } else {
                }
            }
            l85 = l3;
            s_i64_0 = ops::i64_load(vm, 0, l55, 8u32)?;
            l86 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l87 = ops::i64_extend_i32_u(s_i32_0);
            'blk_14: {
                if ops::i64_le_u(l86, l87) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l85, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l87, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l88 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l85, l86, l87, host)?;
                    l89 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                    s_i32_0 = l90;
                } else {
                    l91 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                    l93 = l92;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store8(vm, 0, l94, 0u32, l91)?;
                    ops::i32_store(vm, 0, l94, 4u32, l93)?;
                    s_i32_0 = l94;
                }
            }
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                    l96 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l96, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    s_i32_0 = l97;
                }
            }
            l3 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            'blk_17: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l98 = l2;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l100, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l100, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l100, 32u32, 8315162648046563419i64)?;
                    ops::i32_store8(vm, 0, l100, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l100, 41u32, 114i32)?;
                    ops::i32_store8(vm, 0, l100, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l100, 43u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l101 = s_i32_1;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l101, 16u32, 7955925802383534452i64)?;
                    ops::i32_store8(vm, 0, l101, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l101, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l101, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l101, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l101, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l100, l101, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l102 = s_i32_1;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l102, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l102, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l102, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l102, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l102, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l103 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l104, 4u32, l99)?;
                    ops::i32_store(vm, 0, l104, 8u32, l103)?;
                    l105 = l104;
                    return Ok(l105);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                    l106 = s_i32_0;
                    l107 = l2;
                    l108 = 0i32;
                    l109 = l106;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, l107)?;
                    ops::i32_store8(vm, 0, l110, 4u32, l108)?;
                    ops::i32_store(vm, 0, l110, 8u32, l109)?;
                    l111 = l110;
                    return Ok(l111);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_18: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            vm.deduct_1(host)?;
            l112 = l2;
            l113 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l114, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l114, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l114, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l114, 40u32, 8749489599638892137i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l115 = s_i32_1;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l115, 16u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l115, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l115, 25u32, 115i32)?;
            ops::i32_store8(vm, 0, l115, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l115, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l115, 28u32, 105i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l114, l115, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l116 = s_i32_1;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l116, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l116, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l116, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l116, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l117 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, l112)?;
            ops::i32_store8(vm, 0, l118, 4u32, l113)?;
            ops::i32_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            return Ok(l119);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l120 = l2;
    l121 = 1i32;
    l122 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l123 = s_i32_0;
    ops::i32_store(vm, 0, l123, 0u32, l120)?;
    ops::i32_store8(vm, 0, l123, 4u32, l121)?;
    ops::i32_store(vm, 0, l123, 8u32, l122)?;
    l124 = l123;
    return Ok(l124);
    }

    #[inline(never)]
    pub fn f_58259e10b3f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l43, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l43, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l43, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l43, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l43, 42u32, 111i32)?;
            ops::i32_store8(vm, 0, l43, 43u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 7359007571194307958i64)?;
            ops::i32_store8(vm, 0, l44, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l44, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l44, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l44, 27u32, 100i32)?;
            ops::i32_store8(vm, 0, l44, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l44, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7310595060052029033i64)?;
            ops::i64_store(vm, 0, l45, 24u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l45, 32u32, 8390039475830484595i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l45, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l41)?;
            ops::i32_store8(vm, 0, l47, 4u32, l42)?;
            ops::i32_store(vm, 0, l47, 8u32, l46)?;
            l48 = l47;
            l49 = l6;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l48)?;
            ops::i32_store(vm, 0, l50, 4u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, l52, 0i32, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = l53;
            l55 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l54)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l53, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l59 = l58;
            l60 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, l59)?;
            ops::i32_store(vm, 0, l61, 4u32, l60)?;
            l62 = l61;
            return Ok(l62);
        } else {
        }
    }
    'blk_21: {
        if l8 != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l58, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l5, l11, s_i32_2, host)?;
        } else {
            s_i32_2 = ops::i32_load(vm, 0, l58, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l5, l9, s_i32_2, host)?;
        }
    }
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
    'blk_22: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l64 = l5;
            l65 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l64)?;
            ops::i32_store8(vm, 0, l67, 4u32, l65)?;
            ops::i32_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            l69 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, l68)?;
            ops::i32_store(vm, 0, l70, 4u32, l69)?;
            l71 = l70;
            return Ok(l71);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l63, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l5, s_i32_1, l2, host)?;
    l72 = s_i32_0;
    l73 = l72;
    l74 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l75 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l75, 0u32, l73)?;
    ops::i32_store(vm, 0, l75, 4u32, l74)?;
    l76 = l75;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_3c16b9b5e27f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    vm.set_mapped_i32(g_map, 24usize, -1i32)?;
    l38 = 0i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    vm.set_mapped_i32(g_map, 25usize, l40)?;
    l41 = 8589934592i64;
    l42 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    vm.set_mapped_i32(g_map, 26usize, l43)?;
    l44 = 12884901887i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    vm.set_mapped_i32(g_map, 27usize, l46)?;
    l47 = -1i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    vm.set_mapped_i32(g_map, 28usize, l49)?;
    l50 = 1114112i64;
    l51 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    vm.set_mapped_i32(g_map, 29usize, l52)?;
    l53 = 2228224i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    vm.set_mapped_i32(g_map, 30usize, l55)?;
    l56 = 3342336i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    vm.set_mapped_i32(g_map, 31usize, l58)?;
    l59 = 1116039i64;
    l60 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    vm.set_mapped_i32(g_map, 32usize, l61)?;
    l62 = 15i64;
    l63 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    vm.set_mapped_i32(g_map, 33usize, l64)?;
    l65 = 1114111i64;
    l66 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    vm.set_mapped_i32(g_map, 34usize, l67)?;
    l68 = 55296i64;
    l69 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    vm.set_mapped_i32(g_map, 35usize, l70)?;
    l71 = 57343i64;
    l72 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    vm.set_mapped_i32(g_map, 36usize, l73)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_b7ba489a6aae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l1, 247i32);
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_8f78088c7159(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 249i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l1, 250i32);
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_d34b5319eb40(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_3: {
                if ops::i32_eq(l7, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 247i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l8 = 248i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l7, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l7, 250i32);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l8 = 251i32;
                        } else {
                            l9 = l3;
                            return Ok(l9);
                        }
                    }
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            l10 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                        break 'blk_7;
                    }
                    l11 = 1114112i64;
                    l12 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l13 = s_i32_2;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l13, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l14 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l14, 255i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l14, 2239i32);
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l15 = ops::i64_add(l3, 1i64);
                            'blk_11: {
                                if ops::i32_eq(l14, 2239i32) != 0 {
                                    'blk_12: {
                                        if ops::i64_lt_u(l15, l2) != 0 {
                                            l16 = 1114112i64;
                                            l17 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l18 = s_i32_2;
                                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l15, l18, host)?;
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
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l3 = ops::i64_add(l3, 3i64);
                                } else {
                                    l3 = ops::i64_add(l3, 2i64);
                                }
                            }
                            'blk_14: {
                                if ops::i64_gt_u(l3, l2) != 0 {
                                    l3 = l2;
                                } else {
                                }
                            }
                        } else {
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_15: {
                                if ops::i32_eq(l14, l8) != 0 {
                                    l10 = 1i32;
                                    break 'blk_7;
                                } else {
                                }
                            }
                        }
                    }
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            'blk_16: {
                if ops::i32_eqz(l10) != 0 {
                    l19 = l3;
                    return Ok(l19);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l20 = l3;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_a6b6e44380da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 2i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l1)) != 0 {
                break 'blk_3;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l11 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l11, 255i32) != 0 {
                    l7 = ops::i64_add(l7, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l7, l1) != 0 {
                            l12 = 0i32;
                            return Ok(l12);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l11, 261i32) != 0 {
                            l13 = ops::i64_eq(ops::i64_add(l7, 1i64), l1);
                            return Ok(l13);
                        } else {
                            l7 = ops::i64_add(l7, 1i64);
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l14 = 0i32;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_2e3c70c83131(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 5i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_2;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l10 = 0i32;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 2i64, l13, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 280i32) != 0 {
            l14 = 0i32;
            return Ok(l14);
        } else {
        }
    }
    l15 = 3i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l15, l1)) != 0 {
                break 'blk_5;
            }
            l16 = 1114112i64;
            l17 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_2;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l15, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l19 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l19, 255i32) != 0 {
                    l15 = ops::i64_add(l15, 2i64);
                    'blk_8: {
                        if ops::i64_gt_u(l15, l1) != 0 {
                            l20 = 0i32;
                            return Ok(l20);
                        } else {
                        }
                    }
                    continue 'blk_6;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l19, 261i32) != 0 {
                    l21 = ops::i64_eq(ops::i64_add(l15, 1i64), l1);
                    return Ok(l21);
                } else {
                }
            }
            l15 = ops::i64_add(l15, 1i64);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l22 = 0i32;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_898733027aaf_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l1));
        } else {
        }
    }
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l5 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    let __t0 = l0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_898733027aaf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_898733027aaf_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_49acadc9945d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l6 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l6, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_eq(l6, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l6, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l6, 2240i32);
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l6, 2217i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_7: {
                if ops::i32_eq(l6, 2223i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l6, 2224i32);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            return Ok(l8);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_eq(l6, 2230i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l6, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l6, 2200i32);
                }
            }
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_e32183a8b946(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = ops::i64_add(l1, 1i64);
    l6 = 1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l8 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(l7, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = ops::i32_ne(l8, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    'blk_5: {
                        if ops::i64_lt_u(l5, l4) != 0 {
                            s_i32_0 = ops::i64_gt_u(l6, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    l12 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eq(l12, 255i32) != 0 {
                            l5 = ops::i64_add(l5, 2i64);
                            'blk_7: {
                                if ops::i64_gt_u(l5, l4) != 0 {
                                    l5 = l4;
                                } else {
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_8: {
                        if ops::i32_eq(l12, l7) != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_9: {
                                if ops::i32_eq(l12, l8) != 0 {
                                    l6 = ops::i64_sub(l6, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    l5 = ops::i64_add(l5, 1i64);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l13 = l5;
            return Ok(l13);
        } else {
        }
    }
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            'blk_12: {
                if ops::i64_lt_u(l5, l4) != 0 {
                    s_i32_0 = ops::i64_gt_u(l6, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_10;
            }
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_2;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l16, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l17, host)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                    'blk_14: {
                        if ops::i64_gt_u(l5, l4) != 0 {
                            l5 = l4;
                        } else {
                        }
                    }
                    continue 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l2, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l3, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_sub(l6, 1i64);
                        } else {
                        }
                    }
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l18 = l5;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_d7254f2bac24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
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
    let mut l15: i32 = 0i32;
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
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 559i32) != 0 {
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l1, 2i64), l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 560i32) != 0 {
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l1, 1i64), l14, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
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
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_e7832223903b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    l2 = 0i64;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                break 'blk_1;
            }
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    l2 = ops::i64_add(l2, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l2, l1) != 0 {
                            l2 = l1;
                        } else {
                        }
                    }
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l2, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_10;
                            }
                            l9 = 1114112i64;
                            l10 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l11 = s_i32_2;
                            ops::i64_store(vm, 0, l11, 0u32, l9)?;
                            ops::i64_store(vm, 0, l11, 8u32, l10)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_12: {
                                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                                    l2 = ops::i64_add(l2, 1i64);
                                    break 'blk_10;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l8, 270i32) != 0 {
                    l12 = 1114382i64;
                    l13 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_2;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = 1114383i64;
                    l16 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_3;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l2, l14, l17, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l8, 260i32) != 0 {
                    l18 = 1114372i64;
                    l19 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_2;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = 1114373i64;
                    l22 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l23 = s_i32_3;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l2, l20, l23, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_15: {
                if ops::i32_ne(l8, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, 0i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l24 = 1i32;
                            return Ok(l24);
                        } else {
                        }
                    }
                    l3 = ops::i32_eq(l8, 6i32);
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
            l25 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_17: {
                if ops::i32_ne(l25, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l25, l3, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l26 = 1i32;
                    return Ok(l26);
                } else {
                }
            }
            l3 = 0i32;
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l27 = 0i32;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_9d4377adb44a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 2i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l6 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l6, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l6, 247i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            'blk_4: {
                if ops::i32_eq(l6, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l6, 250i32);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 251i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l7 = s_i32_0;
    'blk_6: {
        if ops::i32_eq(l7, 0i32) != 0 {
            l8 = 0i32;
            return Ok(l8);
        } else {
        }
    }
    l9 = 1i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_7;
            }
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l13 = s_i32_0;
            'blk_9: {
                if ops::i32_eq(l13, 255i32) != 0 {
                    l9 = ops::i64_add(l9, 2i64);
                    'blk_10: {
                        if ops::i64_gt_u(l9, l1) != 0 {
                            l14 = 0i32;
                            return Ok(l14);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eq(l13, l7) != 0 {
                            l15 = ops::i64_eq(ops::i64_add(l9, 1i64), l1);
                            return Ok(l15);
                        } else {
                            l9 = ops::i64_add(l9, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l16 = 0i32;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_5030769180d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 3i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 270i32) != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l1)) != 0 {
                break 'blk_3;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l11 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l11, 255i32) != 0 {
                    l7 = ops::i64_add(l7, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l7, l1) != 0 {
                            l12 = 0i32;
                            return Ok(l12);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l11, 271i32) != 0 {
                            l13 = ops::i64_eq(ops::i64_add(l7, 1i64), l1);
                            return Ok(l13);
                        } else {
                            'blk_8: {
                                if ops::i32_eq(l11, 270i32) != 0 {
                                    l14 = 0i32;
                                    return Ok(l14);
                                } else {
                                    l7 = ops::i64_add(l7, 1i64);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l15 = 0i32;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_226d7b6fab88(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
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
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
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
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 2319414496527074336i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l12, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l12, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l12, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l6)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l16, l2) != 0 {
            l17 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 3328220813058065440i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 2319695971503785006i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l23, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l23, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l23, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l23, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l17)?;
            ops::i32_store(vm, 0, l25, 4u32, l22)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    l27 = 1114112i64;
    l28 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_2;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l29, host)?;
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l30, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            l31 = 1i64;
            l16 = ops::i64_add(l16, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i64_lt_u(l16, l2) != 0 {
                            s_i32_0 = ops::i64_gt_u(l31, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l32 = 1114112i64;
                    l33 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_2;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l34, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l35 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eq(l35, 255i32) != 0 {
                            l16 = ops::i64_add(l16, 2i64);
                        } else {
                            'blk_9: {
                                if ops::i32_eq(l35, 262i32) != 0 {
                                    l31 = ops::i64_add(l31, 1i64);
                                } else {
                                    'blk_10: {
                                        if ops::i32_eq(l35, 263i32) != 0 {
                                            l31 = ops::i64_sub(l31, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l16 = ops::i64_add(l16, 1i64);
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            vm.deduct_1(host)?;
            'blk_11: {
                if ops::i64_gt_u(l31, 0i64) != 0 {
                    l36 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    l39 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l42, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l42, 24u32, 3328782663499858976i64)?;
                    ops::i64_store(vm, 0, l42, 32u32, 2320257821945578542i64)?;
                    ops::i32_store8(vm, 0, l42, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l42, 41u32, 121i32)?;
                    ops::i32_store8(vm, 0, l42, 42u32, 112i32)?;
                    ops::i32_store8(vm, 0, l42, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l43 = s_i32_1;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l43, 16u32, 2338042638363879456i64)?;
                    ops::i32_store8(vm, 0, l43, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l43, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l43, 26u32, 115i32)?;
                    ops::i32_store8(vm, 0, l43, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l43, 28u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l42, l43, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l44 = s_i32_1;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 8389754637776527461i64)?;
                    ops::i32_store8(vm, 0, l44, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 25u32, 102i32)?;
                    ops::i32_store8(vm, 0, l44, 26u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l44, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l44, 29u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l44, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l36)?;
                    ops::i32_store(vm, 0, l46, 4u32, l41)?;
                    ops::i32_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    return Ok(l47);
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l30, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    vm.deduct_1(host)?;
                    l16 = ops::i64_add(l16, 1i64);
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    vm.deduct_1(host)?;
    l48 = s_i32_0;
    l49 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l16, l2)) != 0 {
                break 'blk_13;
            }
            l50 = 1114112i64;
            l51 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_2;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l52, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l53, host)?;
            l54 = s_i32_0;
            'blk_15: {
                if ops::i32_eq(l54, 271i32) != 0 {
                    l16 = ops::i64_add(l16, 1i64);
                    l49 = 1i32;
                    break 'blk_13;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l54, 2239i32) != 0 {
                    l55 = ops::i64_add(l16, 1i64);
                    'blk_17: {
                        if ops::i64_ge_u(l55, l2) != 0 {
                            l56 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            l58 = l57;
                            l59 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, l58)?;
                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                            l61 = l60;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l62, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l62, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l62, 32u32, 2334382385932429600i64)?;
                            ops::i32_store8(vm, 0, l62, 40u32, 91i32)?;
                            ops::i32_store8(vm, 0, l62, 41u32, 105i32)?;
                            ops::i32_store8(vm, 0, l62, 42u32, 100i32)?;
                            ops::i32_store8(vm, 0, l62, 43u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l63 = s_i32_1;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 8i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 8i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 6733555896236471406i64)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l62, l63, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l64 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, l56)?;
                            ops::i32_store(vm, 0, l65, 4u32, l61)?;
                            ops::i32_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            return Ok(l66);
                        } else {
                        }
                    }
                    l67 = 1114112i64;
                    l68 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l69 = s_i32_2;
                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l55, l69, host)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l70, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l71 = ops::i64_add(l16, 2i64);
                            'blk_19: {
                                if ops::i64_ge_u(l71, l2) != 0 {
                                    l72 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    l74 = l73;
                                    l75 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, l74)?;
                                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                    l77 = l76;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                    ops::i32_store(vm, 0, l78, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l78, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l78, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l78, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l79 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l79, 16u32, 7152877783871678049i64)?;
                                    ops::i32_store8(vm, 0, l79, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l79, 25u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l79, 26u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l79, 27u32, 51i32)?;
                                    ops::i32_store8(vm, 0, l79, 28u32, 57i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l78, l79, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                                    l80 = s_i32_1;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l80, 16u32, 2334382385932429600i64)?;
                                    ops::i64_store(vm, 0, l80, 24u32, 7379557481919572315i64)?;
                                    ops::i32_store8(vm, 0, l80, 32u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l80, 33u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l80, 34u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l80, 35u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l80, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l81 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, l72)?;
                                    ops::i32_store(vm, 0, l82, 4u32, l77)?;
                                    ops::i32_store(vm, 0, l82, 8u32, l81)?;
                                    l83 = l82;
                                    return Ok(l83);
                                } else {
                                }
                            }
                            l84 = 1114112i64;
                            l85 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l86 = s_i32_3;
                            ops::i64_store(vm, 0, l86, 0u32, l84)?;
                            ops::i64_store(vm, 0, l86, 8u32, l85)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l71, l86, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, s_i32_1, host)?;
                            l16 = ops::i64_add(l71, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, l70, host)?;
                            l16 = ops::i64_add(l55, 1i64);
                        }
                    }
                } else {
                    'blk_20: {
                        if ops::i32_eq(l54, 255i32) != 0 {
                            l87 = ops::i64_add(l16, 1i64);
                            'blk_21: {
                                if ops::i64_ge_u(l87, l2) != 0 {
                                    l88 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    l91 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, l90)?;
                                    ops::i64_store(vm, 0, l92, 8u32, l91)?;
                                    l93 = l92;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                    ops::i32_store(vm, 0, l94, 4u32, 35i32)?;
                                    ops::i32_store(vm, 0, l94, 8u32, 35i32)?;
                                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l94, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l94, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l94, 32u32, 6566359738646490729i64)?;
                                    ops::i64_store(vm, 0, l94, 40u32, 7594873770396181609i64)?;
                                    ops::i32_store8(vm, 0, l94, 48u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l94, 49u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l94, 50u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l94, host)?;
                                    l95 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store(vm, 0, l96, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l96, 4u32, l93)?;
                                    ops::i32_store(vm, 0, l96, 8u32, l95)?;
                                    l97 = l96;
                                    return Ok(l97);
                                } else {
                                }
                            }
                            l98 = 1114112i64;
                            l99 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l100 = s_i32_3;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l87, l100, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, s_i32_1, host)?;
                            l16 = ops::i64_add(l87, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, l53, host)?;
                            l16 = ops::i64_add(l16, 1i64);
                        }
                    }
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l48, host)?;
    l101 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l49) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l102 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            l104 = l103;
            l105 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l108, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l108, 24u32, 8101242494742634596i64)?;
            ops::i64_store(vm, 0, l108, 32u32, 3977277031638399348i64)?;
            ops::i64_store(vm, 0, l108, 40u32, 3977277031639297584i64)?;
            ops::i64_store(vm, 0, l108, 48u32, 8389754637776527409i64)?;
            ops::i32_store8(vm, 0, l108, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l108, 57u32, 102i32)?;
            ops::i32_store8(vm, 0, l108, 58u32, 105i32)?;
            ops::i32_store8(vm, 0, l108, 59u32, 101i32)?;
            ops::i32_store8(vm, 0, l108, 60u32, 114i32)?;
            ops::i32_store8(vm, 0, l108, 61u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l108, host)?;
            l109 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l110 = s_i32_0;
            ops::i32_store(vm, 0, l110, 0u32, l102)?;
            ops::i32_store(vm, 0, l110, 4u32, l107)?;
            ops::i32_store(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            return Ok(l111);
        } else {
        }
    }
    l112 = 0i32;
    l113 = l101;
    l114 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, l113)?;
    ops::i64_store(vm, 0, l115, 8u32, l114)?;
    l116 = l115;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l117 = s_i32_0;
    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
    l118 = l117;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l119 = s_i32_0;
    ops::i32_store(vm, 0, l119, 0u32, l112)?;
    ops::i32_store(vm, 0, l119, 4u32, l116)?;
    ops::i32_store(vm, 0, l119, 8u32, l118)?;
    l120 = l119;
    return Ok(l120);
    }

    #[inline(never)]
    pub fn f_d415e1a0e1ef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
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
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l21, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l25, host)?;
            l26 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l26, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l26, 2239i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l27 = ops::i64_add(l21, 1i64);
                    'blk_7: {
                        if ops::i64_lt_u(l27, l8) != 0 {
                            l28 = 1114112i64;
                            l29 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l30 = s_i32_2;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l27, l30, host)?;
                            l31 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l31, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l31, host)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            l21 = ops::i64_add(l27, 1i64);
                        } else {
                            l19 = l26;
                            l20 = 1i32;
                            l21 = l27;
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
                    l32 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l26, l32) != 0 {
                            l12 = 0i32;
                            l14 = 0i32;
                            l15 = 0i32;
                            l16 = 0i32;
                            l17 = 0i32;
                            l18 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                            l19 = l26;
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
                                if ops::i32_eq(l26, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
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
                    l33 = s_i32_0;
                    'blk_23: {
                        if l33 != 0 {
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
                            l34 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l11, l25, l2, l32, l34, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                            l11 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l36 = l35;
                                    return Ok(l36);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l35, 8u32)?;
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
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    'blk_29: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_30: {
                if ops::i32_eq(l26, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l26, 247i32);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l26, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l26, 250i32);
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 251i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l19 = l26;
                    vm.deduct_1(host)?;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_34: {
                if ops::i32_eq(l26, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l14 = 1i32;
                    vm.deduct_1(host)?;
                    l15 = 0i32;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l1, l21, l8, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l38 = l1;
                            l39 = ops::i64_add(l21, 1i64);
                            s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                            l40 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l39, l40) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l40, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l41 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l38, l39, l40, host)?;
                                    l42 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store8(vm, 0, l43, 0u32, l41)?;
                                    ops::i32_store(vm, 0, l43, 4u32, l42)?;
                                    s_i32_0 = l43;
                                } else {
                                    l44 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                    l46 = l45;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l47 = s_i32_0;
                                    ops::i32_store8(vm, 0, l47, 0u32, l44)?;
                                    ops::i32_store(vm, 0, l47, 4u32, l46)?;
                                    s_i32_0 = l47;
                                }
                            }
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                                    l49 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l49, host)?;
                                } else {
                                }
                            }
                            l15 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                            l21 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_39: {
                if ops::i32_eq(l26, 260i32) != 0 {
                    vm.deduct_1(host)?;
                    l50 = 1114112i64;
                    l51 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_2;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 1i64), l52, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l53 = s_i32_0;
                    l54 = 1114112i64;
                    l55 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_2;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 2i64), l56, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l57 = s_i32_0;
                    l58 = 1114112i64;
                    l59 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_2;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 3i64), l60, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l61 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    'blk_40: {
                        if ops::i32_eq(l53, 262i32) != 0 {
                            s_i32_0 = ops::i32_eq(l57, 280i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l17 = 1i32;
                            'blk_42: {
                                if ops::i32_eq(l53, 640i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_43: {
                                        if ops::i32_eq(l53, 262i32) != 0 {
                                            'blk_44: {
                                                if ops::i32_eq(l57, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_45: {
                                                        if ops::i32_eq(l57, 310i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l61, 640i32);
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
                                    s_i32_0 = ops::i32_eq(l53, 262i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l1, l21, l8, host)?;
                                    l62 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                                    'blk_48: {
                                        if s_i32_0 != 0 {
                                            l63 = l1;
                                            l64 = ops::i64_add(l21, 1i64);
                                            s_i64_0 = ops::i64_load(vm, 0, l62, 8u32)?;
                                            l65 = s_i64_0;
                                            'blk_49: {
                                                if ops::i64_le_u(l64, l65) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l63, 4u32)?;
                                                    s_i32_0 = ops::i64_le_u(l65, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l66 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l63, l64, l65, host)?;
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
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                                                    l74 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l74, host)?;
                                                } else {
                                                }
                                            }
                                            l19 = 263i32;
                                            l20 = 1i32;
                                            s_i64_0 = ops::i64_load(vm, 0, l62, 8u32)?;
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
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_52: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_53: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l11, l25, l2, l20, l19, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            l76 = l75;
                            return Ok(l76);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_55: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l75, 8u32)?;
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
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
            l19 = l26;
            l20 = 1i32;
            l21 = ops::i64_add(l21, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l77 = l11;
    l78 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l10, host)?;
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l77)?;
    ops::i32_store8(vm, 0, l80, 4u32, l78)?;
    ops::i32_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_0797209896bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = 1114723i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    l8 = 1114683i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1114726i64;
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
    l18 = l17;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l22, host)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l24 = l3;
                        l25 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                        l26 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, l24)?;
                        ops::i32_store8(vm, 0, l27, 4u32, l25)?;
                        ops::i32_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        return Ok(l28);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                l31 = s_i32_0;
                l32 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l32, l31) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                        l33 = s_i32_0;
                        'blk_7: {
                            s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l35 = l3;
                                    l36 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l35)?;
                                    ops::i32_store8(vm, 0, l38, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l40, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l40, host)?;
                                            l41 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                            l3 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l42 = l41;
                                                    return Ok(l42);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    'blk_13: {
                                                        if ops::i32_eqz(l2) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_7;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                    l43 = l40;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l44 = s_i32_2;
                                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                                    ops::i32_store(vm, 0, l44, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 16u32, l43)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l44, host)?;
                                                    l45 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l46 = l45;
                                                            return Ok(l46);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l47 = l3;
                                                            l48 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            l49 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l50 = s_i32_0;
                                                            ops::i32_store(vm, 0, l50, 0u32, l47)?;
                                                            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
                                                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                                                            l51 = l50;
                                                            return Ok(l51);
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
                        l32 = ops::i32_add(l32, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l52, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l52, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l54 = l53;
                    return Ok(l54);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    'blk_21: {
                        if l2 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l53, 8u32)?;
                            l55 = l52;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l56 = s_i32_2;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l56, 16u32, l55)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l56, host)?;
                            l57 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l58 = l57;
                                    return Ok(l58);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    l59 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                    'blk_25: {
                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            l60 = 1114112i64;
                                            l61 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l62 = s_i32_2;
                                            ops::i64_store(vm, 0, l62, 0u32, l60)?;
                                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l59, 0i64, l62, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l63 = l3;
                                            l64 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                                            l65 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                            l66 = s_i32_0;
                                            ops::i32_store(vm, 0, l66, 0u32, l63)?;
                                            ops::i32_store8(vm, 0, l66, 4u32, l64)?;
                                            ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                            l67 = l66;
                                            return Ok(l67);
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
        }
    }
    l68 = l3;
    l69 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    l71 = l70;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, l68)?;
    ops::i32_store8(vm, 0, l72, 4u32, l69)?;
    ops::i32_store(vm, 0, l72, 8u32, l71)?;
    vm.deduct_1(host)?;
    l73 = l72;
    return Ok(l73);
    }

    #[inline(never)]
    pub fn f_ed0cd21837b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_lt_u(l3, 2i64) != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_2;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l3, 1i64), l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l11 = l0;
            l12 = 1i64;
            l13 = ops::i64_sub(l3, 1i64);
            'blk_5: {
                if ops::i64_le_u(l12, l13) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l13, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l11, l12, l13, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l14)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                } else {
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                }
            }
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = l22;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l23 = s_i32_0;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_b91d5387f1ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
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
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            l14 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l14, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l14, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l15 = ops::i64_add(l9, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l15, l8) != 0 {
                            l16 = 1114112i64;
                            l17 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l18 = s_i32_3;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l15, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l15, 1i64);
                        } else {
                            l9 = l15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l14, 203i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l14, 6i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    'blk_8: {
                        if ops::i32_eq(l14, 203i32) != 0 {
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
                        }
                    }
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_9;
                            }
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_2;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l22, host)?;
                            l23 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l23, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l23, host)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, l19) != 0 {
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
                if ops::i32_eq(l14, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_13;
                            }
                            l24 = 1114112i64;
                            l25 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l26 = s_i32_2;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l26, host)?;
                            l27 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                            l28 = s_i32_0;
                            'blk_15: {
                                if ops::i32_eq(l28, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l28, 2239i32);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l27, host)?;
                                    l29 = ops::i64_add(l9, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l29, l8) != 0 {
                                            l30 = 1114112i64;
                                            l31 = 0i64;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l32 = s_i32_3;
                                            ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l29, l32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                                            l9 = ops::i64_add(l29, 1i64);
                                        } else {
                                            l9 = l29;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l27, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            'blk_18: {
                                if ops::i32_eq(l28, 271i32) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_19: {
                if ops::i32_ne(l14, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, s_i32_2, l6, l3, l4, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l34 = l5;
                                    l35 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store(vm, 0, l37, 0u32, l34)?;
                                    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                    l38 = l37;
                                    return Ok(l38);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l33, 8u32)?;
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
                        if ops::i32_eq(l14, 1927i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l14, 260i32);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_25: {
                                if ops::i32_eq(l14, 1928i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l14, 261i32);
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
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l13, host)?;
            l39 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_28: {
                if ops::i32_ne(l39, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l39, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, s_i32_2, l6, l3, l4, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l41 = l5;
                                    l42 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, l41)?;
                                    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
                                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                                    l45 = l44;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l46, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 14usize, l5, l13, l46, l6, l3, l4, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                    'blk_33: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l48 = l47;
                            return Ok(l48);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l47, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l46, s_i32_1, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l46, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, l46, l6, l3, l4, host)?;
                    l49 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            l50 = l5;
                            l51 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l53, 4u32, l51)?;
                            ops::i32_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            return Ok(l54);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l49, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l55 = l5;
    l56 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, l55)?;
    ops::i32_store8(vm, 0, l58, 4u32, l56)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_30ba28b0780c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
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
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l8 = ops::i64_add(l2, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l8, l1) != 0 {
                            s_i64_0 = ops::i64_add(l8, 1i64);
                        } else {
                            s_i64_0 = l8;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l7, 203i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_7;
                            }
                            l9 = 1114112i64;
                            l10 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l11 = s_i32_2;
                            ops::i64_store(vm, 0, l11, 0u32, l9)?;
                            ops::i64_store(vm, 0, l11, 8u32, l10)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l12 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_9: {
                                if ops::i32_eq(l12, 204i32) != 0 {
                                    break 'blk_7;
                                } else {
                                }
                            }
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l7, 6i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_11;
                            }
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l16 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l16, 7i32) != 0 {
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
            'blk_14: {
                if ops::i32_eq(l7, 270i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_15;
                            }
                            l17 = 1114112i64;
                            l18 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_2;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l19, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l20 = s_i32_0;
                            'blk_17: {
                                if ops::i32_eq(l20, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l20, 2239i32);
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l21 = ops::i64_add(l2, 1i64);
                                    'blk_19: {
                                        if ops::i64_lt_u(l21, l1) != 0 {
                                            s_i64_0 = ops::i64_add(l21, 1i64);
                                        } else {
                                            s_i64_0 = l21;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_16;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_20: {
                                if ops::i32_eq(l20, 271i32) != 0 {
                                    break 'blk_15;
                                } else {
                                }
                            }
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_21: {
                if ops::i32_ne(l7, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l22 = 1i32;
                            return Ok(l22);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
            l23 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_23: {
                if ops::i32_ne(l23, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l24 = 1i32;
                            return Ok(l24);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l25, host)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l26 = 1i32;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, s_i32_1, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l25, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    return Ok(l27);
                } else {
                }
            }
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = 0i32;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_ce275cd22a80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = 1114684i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l7;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l8)?;
            ops::i32_store8(vm, 0, l12, 4u32, l9)?;
            ops::i32_store8(vm, 0, l12, 5u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l19 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l19, host)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                        l7 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l21 = l7;
                                l22 = 0i32;
                                l23 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                l24 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l25 = s_i32_0;
                                ops::i32_store(vm, 0, l25, 0u32, l21)?;
                                ops::i32_store8(vm, 0, l25, 4u32, l22)?;
                                ops::i32_store8(vm, 0, l25, 5u32, l23)?;
                                ops::i32_store(vm, 0, l25, 8u32, l24)?;
                                l26 = l25;
                                return Ok(l26);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                        l28 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l2, host)?;
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                l29 = l7;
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
                                                return Ok(l35);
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
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l36 = l7;
    l37 = 1i32;
    l38 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, l36)?;
    ops::i32_store8(vm, 0, l41, 4u32, l37)?;
    ops::i32_store8(vm, 0, l41, 5u32, l38)?;
    ops::i32_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_a62a7501dc4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1114698i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_6;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l5, 1i32, l1, 0i32, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l10;
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store8(vm, 0, l15, 4u32, l12)?;
            ops::i32_store8(vm, 0, l15, 5u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l22 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l10, l22, l2, host)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                        l10 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                        'blk_6: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l24 = l23;
                                return Ok(l24);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l25 = l10;
                                l26 = 1i32;
                                l27 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l28 = s_i32_0;
                                ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                l29 = l28;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                l30 = s_i32_0;
                                ops::i32_store(vm, 0, l30, 0u32, l25)?;
                                ops::i32_store8(vm, 0, l30, 4u32, l26)?;
                                ops::i32_store8(vm, 0, l30, 5u32, l27)?;
                                ops::i32_store(vm, 0, l30, 8u32, l29)?;
                                l31 = l30;
                                return Ok(l31);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l32 = l10;
    l33 = 1i32;
    l34 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l32)?;
    ops::i32_store8(vm, 0, l37, 4u32, l33)?;
    ops::i32_store8(vm, 0, l37, 5u32, l34)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_bff74eab5e9d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
            l12 = 1114112i64;
            l13 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_2;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l11, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
            l16 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l16, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l16, 2239i32);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l15, host)?;
                    l17 = ops::i64_add(l11, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l17, l9) != 0 {
                            l18 = 1114112i64;
                            l19 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l20 = s_i32_3;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                            l11 = ops::i64_add(l17, 1i64);
                        } else {
                            l11 = l17;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_7: {
                if ops::i32_eq(l16, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l21, host)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l22 = 1114372i64;
                            l23 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_1;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            l25 = l24;
                            l26 = l15;
                            l27 = 1114373i64;
                            l28 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_1;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            l30 = l29;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l31 = s_i32_1;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l31, 16u32, l25)?;
                            ops::i32_store(vm, 0, l31, 20u32, l26)?;
                            ops::i32_store(vm, 0, l31, 24u32, l30)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l8, l31, l2, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l33 = l32;
                                    return Ok(l33);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
                                    l34 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                                            l35 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l35, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                            l11 = ops::i64_add(l11, 1i64);
                                            continue 'blk_3;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                            l36 = s_i32_0;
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
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l15, host)?;
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l37 = l8;
    l38 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, l37)?;
    ops::i32_store8(vm, 0, l40, 4u32, l38)?;
    ops::i32_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_99b30a2f8023(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l13: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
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
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l10, 2239i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
                    l11 = ops::i64_add(l5, 1i64);
                    'blk_4: {
                        if ops::i64_lt_u(l11, l3) != 0 {
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l11, l14, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l5, 2i64), l3);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l16 = 1114367i64;
                                    l17 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l18 = s_i32_1;
                                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l18, host)?;
                                    l19 = 1114112i64;
                                    l20 = 0i64;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l21 = s_i32_3;
                                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l5, 2i64), l21, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                                    l5 = ops::i64_add(l5, 3i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, l1) != 0 {
                                    l22 = 1114367i64;
                                    l23 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l24 = s_i32_1;
                                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l24, host)?;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l15, host)?;
                            l5 = ops::i64_add(l11, 1i64);
                        } else {
                            l5 = l11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l10, 255i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
                    l25 = ops::i64_add(l5, 1i64);
                    'blk_9: {
                        if ops::i64_lt_u(l25, l3) != 0 {
                            l26 = 1114112i64;
                            l27 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l28 = s_i32_3;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l28, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                            l5 = ops::i64_add(l25, 1i64);
                        } else {
                            l5 = l25;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l10, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if l2 != 0 {
                            'blk_12: {
                                if ops::i64_eq(l5, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    'blk_13: {
                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l10, 262i32);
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
            l29 = s_i32_0;
            'blk_14: {
                if l29 != 0 {
                    l30 = 1114367i64;
                    l31 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_1;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l32, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l33 = s_i32_0;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_91042a9fd245(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l15, 0i64, l19, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l20 = s_i32_0;
    'blk_3: {
        if ops::i32_ge_u(l20, 584i32) != 0 {
            s_i32_0 = ops::i32_le_u(l20, 593i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_5: {
                if ops::i32_eq(l20, 610i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l20, 627i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l20, 638i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l20, 645i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l20, 646i32);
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
    l21 = s_i32_0;
    'blk_9: {
        if ops::i32_eq(l20, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l20, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if ops::i32_eq(l20, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l20, 2240i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_13: {
                                        if ops::i32_eq(l20, 2206i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_14: {
                                                if ops::i32_eq(l20, 2217i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_15: {
                                                        if ops::i32_eq(l20, 2223i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_16: {
                                                                if ops::i32_eq(l20, 2224i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_17: {
                                                                        if ops::i32_eq(l20, 2230i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_18: {
                                                                                if ops::i32_eq(l20, 2199i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_eq(l20, 2200i32);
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
    l22 = s_i32_0;
    'blk_19: {
        if ops::i64_gt_u(l16, 0i64) != 0 {
            'blk_20: {
                if ops::i32_eqz(l21) != 0 {
                    'blk_21: {
                        if ops::i32_eqz(l22) != 0 {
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
    l23 = s_i32_0;
    'blk_25: {
        if ops::i32_eqz(l23) != 0 {
            l24 = l12;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l24)?;
            ops::i32_store8(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l5, host)?;
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l15, l30, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l3, l4, host)?;
    l33 = s_i32_0;
    l34 = l12;
    l35 = 1i32;
    l36 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_7bf55ae11c57(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l8, l3) != 0 {
                            l9 = l4;
                            return Ok(l9);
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
    l10 = l2;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_63d5328cb85d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l9 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    'blk_5: {
                        if ops::i32_eq(l9, 262i32) != 0 {
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l9, 263i32) != 0 {
                                    l4 = ops::i64_sub(l4, 1i64);
                                    'blk_7: {
                                        if ops::i64_eq(l4, 0i64) != 0 {
                                            l10 = l5;
                                            return Ok(l10);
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
    l11 = l3;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e3c5746bce6c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    l9 = 1114112i64;
    l10 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_2;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l1, 1i64), l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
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
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            l15 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l18 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l19 = s_i32_0;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l18)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 2i64), l3, l2, host)?;
    l23 = s_i64_0;
    'blk_5: {
        if ops::i64_ge_u(ops::i64_add(l23, 1i64), l3) != 0 {
            l24 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l25 = s_i32_0;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l24)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    l29 = 1i32;
    l30 = 263i32;
    l31 = ops::i64_add(l23, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
    ops::i32_store(vm, 0, l32, 4u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_90e532a43c49_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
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
            l26 = 1114112i64;
            l27 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_2;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 0i64, l28, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 586i32) != 0 {
                    l29 = 1114112i64;
                    l30 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_2;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 1i64, l31, host)?;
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
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    l33 = l34;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l2, host)?;
    l35 = s_i32_0;
    l36 = l5;
    'blk_6: {
        if l32 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l37 = l12;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 4708267568373264999i64)?;
                    ops::i32_store8(vm, 0, l39, 40u32, 83i32)?;
                    ops::i32_store8(vm, 0, l39, 41u32, 77i32)?;
                    ops::i32_store8(vm, 0, l39, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l39, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 7526395108282430574i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l40, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l40, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l40, 27u32, 104i32)?;
                    ops::i32_store8(vm, 0, l40, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l40, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l40, 30u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l39, l40, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l37)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l38)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l45 = l12;
                    l46 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l46)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l50 = l12;
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l52, 32u32, 7598807740088020512i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l53, 24u32, 100i32)?;
                    ops::i32_store8(vm, 0, l53, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l53, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l53, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l53, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l52, l53, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l54, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    vm.deduct_1(host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l56, 4u32, l51)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l33 = s_i32_0;
        } else {
            l58 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l59 = s_i32_2;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 16u32, l58)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l25, l59, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l61 = l12;
                    l62 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l61)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l62)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
            l33 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l33, l3, host)?;
    l66 = s_i32_0;
    let __t0 = l12;
    let __t1 = l66;
    let __t2 = l3;
    let __t3 = l35;
    let __t4 = l36;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_90e532a43c49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_90e532a43c49_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8deab181b043(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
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
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l25, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l25, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l25, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l25, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l26, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l26, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l26, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l26, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l26, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l23)?;
            ops::i32_store8(vm, 0, l28, 4u32, l24)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.deduct_1(host)?;
            return Ok(l29);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l30 = l2;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l32, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l32, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l32, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l32, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l33, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l33, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l33, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l33, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l33, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l35 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l35, 0u32, l30)?;
            ops::i32_store8(vm, 0, l35, 4u32, l31)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    l37 = 0i32;
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_2;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l40, host)?;
    l41 = 1114370i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l43, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l37 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    l44 = l1;
    l45 = l3;
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l48, host)?;
    l49 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l49, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l51 = l2;
                    l52 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l54 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l54, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l44 = s_i32_0;
                    l45 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l44, l45, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
            l58 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l45, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l58, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            l59 = s_i32_0;
            l60 = l2;
            l61 = 0i32;
            l62 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l60)?;
            ops::i32_store8(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            return Ok(l64);
        }
    }
    l56 = s_i32_0;
    'blk_12: {
        if l37 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l67, host)?;
                    l68 = 1114371i64;
                    l69 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_1;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l70, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l71 = l2;
                    l72 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l74, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l74, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l74, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l74, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l74, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l75, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l75, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l75, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l75, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l75, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l75, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l75, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l75, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l75, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l75, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l77, 4u32, l72)?;
                    ops::i32_store(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    return Ok(l78);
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
            l79 = l2;
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l81, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l81, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l81, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l81, 40u32, 8243122676036563822i64)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l82 = s_i32_1;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l82, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l82, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l82, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l82, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l82, 28u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l81, l82, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l83, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l83, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l83, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l83, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l79)?;
            ops::i32_store8(vm, 0, l85, 4u32, l80)?;
            ops::i32_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            return Ok(l86);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l87 = 1114112i64;
            l88 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_2;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, 0i64, l89, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l90 = 1114112i64;
            l91 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l92 = s_i32_2;
            ops::i64_store(vm, 0, l92, 0u32, l90)?;
            ops::i64_store(vm, 0, l92, 8u32, l91)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, 0i64, l92, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l93, host)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l95 = l2;
                    l96 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l95)?;
                    ops::i32_store8(vm, 0, l98, 4u32, l96)?;
                    ops::i32_store(vm, 0, l98, 8u32, l97)?;
                    l99 = l98;
                    return Ok(l99);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l100 = s_i32_0;
                    l101 = 1114112i64;
                    l102 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l103 = s_i32_2;
                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l100, 0i64, l103, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l104 = s_i32_0;
                    'blk_20: {
                        if ops::i32_ge_u(l104, 584i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l104, 593i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l104, 610i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l104, 627i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l104, 638i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_25: {
                                                        if ops::i32_eq(l104, 645i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_eq(l104, 646i32);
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
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l105) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l100, host)?;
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
                            l56 = l100;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l56, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l2, l56, l106, host)?;
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l108 = l2;
                    l109 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                    l110 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l111, 4u32, l109)?;
                    ops::i32_store(vm, 0, l111, 8u32, l110)?;
                    l112 = l111;
                    return Ok(l112);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
            l56 = s_i32_0;
        } else {
        }
    }
    l113 = l2;
    l114 = 1i32;
    vm.deduct_1(host)?;
    l115 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, l113)?;
    ops::i32_store8(vm, 0, l116, 4u32, l114)?;
    ops::i32_store(vm, 0, l116, 8u32, l115)?;
    l117 = l116;
    return Ok(l117);
    }

    #[inline(never)]
    pub fn f_dfff0766e49b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = 1114686i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l6;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store8(vm, 0, l11, 5u32, l9)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l15 = s_i32_0;
    l16 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l16, l15) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
            l17 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l18 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l18, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l18, host)?;
                        l19 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l20 = l6;
                                l21 = 0i32;
                                l22 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                                l23 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l24 = s_i32_0;
                                ops::i32_store(vm, 0, l24, 0u32, l20)?;
                                ops::i32_store8(vm, 0, l24, 4u32, l21)?;
                                ops::i32_store8(vm, 0, l24, 5u32, l22)?;
                                ops::i32_store(vm, 0, l24, 8u32, l23)?;
                                l25 = l24;
                                return Ok(l25);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l26 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l26, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l27 = l6;
                                        l28 = 1i32;
                                        l29 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l30 = s_i32_0;
                                        ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                        ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                        l31 = l30;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                        l32 = s_i32_0;
                                        ops::i32_store(vm, 0, l32, 0u32, l27)?;
                                        ops::i32_store8(vm, 0, l32, 4u32, l28)?;
                                        ops::i32_store8(vm, 0, l32, 5u32, l29)?;
                                        ops::i32_store(vm, 0, l32, 8u32, l31)?;
                                        l33 = l32;
                                        return Ok(l33);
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
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l34 = l6;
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
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_c6754b32feaf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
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
    let mut l50: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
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
    l10 = 1114698i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l15 = s_i32_6;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, 1i32, l12, 1i32, l1, 0i32, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l17;
            l19 = 0i32;
            l20 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l18)?;
            ops::i32_store8(vm, 0, l22, 4u32, l19)?;
            ops::i32_store8(vm, 0, l22, 5u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    l24 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l30 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l30, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l31 = 1114695i64;
                        l32 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l33 = s_i32_2;
                        ops::i64_store(vm, 0, l33, 0u32, l31)?;
                        ops::i64_store(vm, 0, l33, 8u32, l32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l17, l30, l33, 1i32, host)?;
                        l34 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        'blk_7: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l35 = l34;
                                return Ok(l35);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
                        l36 = s_i32_0;
                        'blk_8: {
                            if ops::i32_eqz(l36) != 0 {
                                l37 = 1114720i64;
                                l38 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l39 = s_i32_2;
                                ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l17, l30, l39, 1i32, host)?;
                                l40 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                                l17 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                                'blk_9: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l41 = l40;
                                        return Ok(l41);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 5u32)?;
                                l36 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_10: {
                            if l36 != 0 {
                                l24 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, l30, host)?;
                                l42 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                                l17 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                                'blk_11: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l42, 5u32)?;
                                    }
                                }
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        l43 = l42;
                                        return Ok(l43);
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
            l28 = ops::i32_add(l28, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l44 = l17;
    l45 = 1i32;
    l46 = ops::i32_eqz(l24);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    l48 = l47;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, l44)?;
    ops::i32_store8(vm, 0, l49, 4u32, l45)?;
    ops::i32_store8(vm, 0, l49, 5u32, l46)?;
    ops::i32_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_023ccc3edf91(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l28: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    l4 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l4, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l3, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
            l9 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l9, 2576i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l9, 2577i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l9, 2674i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l9, 2675i32);
                                }
                            }
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l9, 262i32) != 0 {
                    l10 = 1114374i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = 1114375i64;
                    l14 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_3;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l12, l15, host)?;
                    l3 = s_i64_0;
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l9, 2672i32) != 0 {
                    l16 = 1114422i64;
                    l17 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_2;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = 1114423i64;
                    l20 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_3;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l3, 1i64), l18, l21, host)?;
                    l3 = s_i64_0;
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l9, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l9, 2679i32);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_13: {
                        if ops::i64_lt_u(l3, l2) != 0 {
                            l22 = 1114112i64;
                            l23 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_2;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l24, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_14: {
                                if ops::i32_eq(s_i32_0, 270i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
                                    l25 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l25, 8u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                                    l26 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                            l27 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            l4 = ops::i64_sub(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = l3;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_7acd477f227e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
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
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
            l9 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l9, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l9, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l9, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l9, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    'blk_9: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l9, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_11;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l13 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l13, 204i32) != 0 {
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
            'blk_14: {
                if ops::i32_eq(l9, 270i32) != 0 {
                    l14 = 1114382i64;
                    l15 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_2;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = 1114383i64;
                    l18 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_3;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l16, l19, host)?;
                    l4 = s_i64_0;
                    'blk_15: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l9, 260i32) != 0 {
                    l20 = 1114372i64;
                    l21 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_2;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = 1114373i64;
                    l24 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_3;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l22, l25, host)?;
                    l4 = s_i64_0;
                    'blk_17: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_18: {
                if ops::i32_eq(l9, 2211i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                    'blk_19: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            l26 = 1114112i64;
                            l27 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l28 = s_i32_2;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l28, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l29 = s_i32_0;
                            'blk_20: {
                                if ops::i32_eq(l29, 2240i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    'blk_21: {
                                        if ops::i32_ne(l29, 270i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                            l30 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                                                    l31 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                    l32 = 1116354i64;
                                                    l33 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l34 = s_i32_1;
                                                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                                                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l34, host)?;
                                                    'blk_23: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                            l35 = 1114711i64;
                                                            l36 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l37 = s_i32_1;
                                                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l37, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                            vm.deduct_1(host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                                                    l4 = s_i64_0;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_25: {
                if ops::i32_eq(l9, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_26: {
                        if ops::i32_eq(l9, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_27: {
                                if ops::i32_eq(l9, 2219i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_28: {
                                        if ops::i32_eq(l9, 2227i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_29: {
                                                if ops::i32_eq(l9, 2233i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l9, 2197i32);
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
            'blk_30: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_31: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            l38 = 1114112i64;
                            l39 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l40 = s_i32_2;
                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l40, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    l42 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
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
            'blk_34: {
                if ops::i32_eq(l9, 2202i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_35: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            l43 = 1114112i64;
                            vm.deduct_1(host)?;
                            l44 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l45 = s_i32_2;
                            ops::i64_store(vm, 0, l45, 0u32, l43)?;
                            ops::i64_store(vm, 0, l45, 8u32, l44)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l45, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, 316i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    l46 = l4;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l46, host)?;
                                    l47 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_7acd477f227e(vm, dispatch, g_map, c_map, l0, l46, l47, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l48 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, l48, host)?;
                                    l4 = l47;
                                }
                            }
                            'blk_37: {
                                if ops::i64_lt_u(l4, l2) != 0 {
                                    l49 = 1114112i64;
                                    l50 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l51 = s_i32_2;
                                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l51, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                                            l53 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l53, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l53, 8u32)?;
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
            l4 = ops::i64_add(l4, 1i64);
            vm.deduct_1(host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l54 = s_i32_0;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_a17657a17dd9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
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
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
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
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    l3 = ops::i64_add(l3, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l3, l2) != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l7, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l7, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l7, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l7, 270i32) != 0 {
                    l8 = 1114382i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    l11 = 1114383i64;
                    l12 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l13 = s_i32_3;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l10, l13, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l7, 260i32) != 0 {
                    l14 = 1114372i64;
                    l15 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_2;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = 1114373i64;
                    l18 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_3;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l16, l19, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l7, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_12;
                            }
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_2;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l22, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l23 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_14: {
                                if ops::i32_eq(l23, 204i32) != 0 {
                                    break 'blk_12;
                                } else {
                                }
                            }
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_15: {
                if ops::i32_eq(l7, 2203i32) != 0 {
                    l24 = ops::i64_add(l3, 2i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l24, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                            l26 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                            l24 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l24, host)?;
                    l27 = s_i64_0;
                    'blk_17: {
                        if ops::i64_lt_u(l27, l2) != 0 {
                            s_i64_0 = l27;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l28 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l24, l28, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l29 = 1i32;
                            return Ok(l29);
                        } else {
                        }
                    }
                    l24 = l27;
                    'blk_19: {
                        if ops::i64_lt_u(l24, l2) != 0 {
                            l30 = 1114112i64;
                            l31 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l32 = s_i32_2;
                            ops::i64_store(vm, 0, l32, 0u32, l30)?;
                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l24, l32, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l24, host)?;
                            l33 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
                            l24 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l24, l2)) != 0 {
                                break 'blk_21;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l24, host)?;
                            l24 = s_i64_0;
                            'blk_23: {
                                if ops::i64_ge_u(l24, l2) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l34 = 1114112i64;
                                    l35 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l36 = s_i32_2;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l24, l36, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 2205i32);
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l24 = ops::i64_add(l24, 1i64);
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l24, host)?;
                            l37 = s_i64_0;
                            'blk_25: {
                                if ops::i64_lt_u(l37, l2) != 0 {
                                    s_i64_0 = l37;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l38 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l24, l38, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l39 = 1i32;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            l24 = l37;
                            'blk_27: {
                                if ops::i64_lt_u(l24, l2) != 0 {
                                    l40 = 1114112i64;
                                    l41 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l42 = s_i32_2;
                                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l24, l42, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l24, host)?;
                                    l43 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                    l24 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    l44 = 1116315i64;
                    l45 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_2;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = 1116316i64;
                    l48 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_3;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l46, l49, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_29: {
                if ops::i32_eq(l7, 2240i32) != 0 {
                    vm.deduct_1(host)?;
                    l50 = 1116352i64;
                    l51 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_2;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = 1116353i64;
                    l54 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_3;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l52, l55, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_30: {
                if ops::i32_eq(l7, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2200i32);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l56 = ops::i64_add(l3, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l56, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                            l58 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l58, 8u32)?;
                            l56 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l56, host)?;
                    l59 = s_i64_0;
                    'blk_33: {
                        if ops::i64_lt_u(l59, l2) != 0 {
                            s_i64_0 = l59;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l60 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l56, l60, host)?;
                    'blk_34: {
                        if s_i32_0 != 0 {
                            l61 = 1i32;
                            return Ok(l61);
                        } else {
                        }
                    }
                    l3 = l59;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_35: {
                if ops::i32_eq(l7, 2223i32) != 0 {
                    l62 = ops::i64_add(l3, 3i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l62, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                            l64 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
                            l62 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l62, host)?;
                    l65 = s_i64_0;
                    'blk_37: {
                        if ops::i64_lt_u(l65, l2) != 0 {
                            s_i64_0 = l65;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l66 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l62, l66, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l67 = 1i32;
                            return Ok(l67);
                        } else {
                        }
                    }
                    l3 = l65;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_39: {
                if ops::i32_eq(l7, 2217i32) != 0 {
                    l68 = 1116329i64;
                    l69 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_2;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = 1116330i64;
                    l72 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l73 = s_i32_3;
                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l70, l73, host)?;
                    l74 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_40: {
                        if ops::i64_lt_u(l74, l2) != 0 {
                            s_i64_2 = l74;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l75 = 1i32;
                            return Ok(l75);
                        } else {
                        }
                    }
                    l3 = l74;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_42: {
                if ops::i32_eq(l7, 2224i32) != 0 {
                    l76 = 1116336i64;
                    l77 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_2;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    l79 = 1116337i64;
                    l80 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_3;
                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l78, l81, host)?;
                    l82 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_43: {
                        if ops::i64_lt_u(l82, l2) != 0 {
                            s_i64_2 = l82;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            l83 = 1i32;
                            return Ok(l83);
                        } else {
                        }
                    }
                    l3 = l82;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_45: {
                if ops::i32_eq(l7, 2230i32) != 0 {
                    l84 = 1116342i64;
                    l85 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_2;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = 1116343i64;
                    l88 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l89 = s_i32_3;
                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l86, l89, host)?;
                    l90 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_46: {
                        if ops::i64_lt_u(l90, l2) != 0 {
                            s_i64_2 = l90;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l91 = 1i32;
                            return Ok(l91);
                        } else {
                        }
                    }
                    l3 = l90;
                    continue 'blk_2;
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l92 = 0i32;
    return Ok(l92);
    }

}
