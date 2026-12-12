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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_6`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_20c03c51a454_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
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
    let mut l133: i64 = 0i64;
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
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l89 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
    l88 = l89;
    l90 = 1116304i64;
    l91 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l92 = s_i32_1;
    ops::i64_store(vm, 0, l92, 0u32, l90)?;
    ops::i64_store(vm, 0, l92, 8u32, l91)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l64, l92, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l1, l16, l88, host)?;
            l93 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 0u32)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l95 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l96 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    l98 = l97;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, l95)?;
                    ops::i32_store(vm, 0, l99, 4u32, l96)?;
                    ops::i32_store(vm, 0, l99, 8u32, l98)?;
                    s_i32_0 = l99;
                } else {
                    l100 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l103 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, l100)?;
                    ops::i32_store(vm, 0, l104, 4u32, l102)?;
                    ops::i32_store(vm, 0, l104, 8u32, l103)?;
                    s_i32_0 = l104;
                }
            }
            l105 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l105));
        } else {
        }
    }
    l106 = 1116333i64;
    l107 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l108 = s_i32_1;
    ops::i64_store(vm, 0, l108, 0u32, l106)?;
    ops::i64_store(vm, 0, l108, 8u32, l107)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l64, l108, host)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l109 = 0i32;
            l110 = l64;
            s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
            l112 = s_i32_0;
            l113 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l113, l112) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l111, ops::i32_mul(l113, 4i32)), 0u32)?;
                    l114 = s_i32_0;
                    'blk_20: {
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l114, s_i32_1, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l109 = 1i32;
                            } else {
                            }
                        }
                    }
                    l113 = ops::i32_add(l113, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            'blk_22: {
                if l109 != 0 {
                    l115 = 1116039i64;
                    l116 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l117 = s_i32_2;
                    ops::i64_store(vm, 0, l117, 0u32, l115)?;
                    ops::i64_store(vm, 0, l117, 8u32, l116)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l1, l64, l117, host)?;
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
                    l125 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                    'blk_24: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l1, host)?;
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
                                    s_i32_0 = ops::i32_load(vm, 0, l126, 12u32)?;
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
                            s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
                            l88 = s_i32_0;
                            l133 = 1116039i64;
                            l134 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l135 = s_i32_3;
                            ops::i64_store(vm, 0, l135, 0u32, l133)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l135, 8u32, l134)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 21usize, l1, l88, l64, l135, host)?;
                            l136 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                            l1 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l136, 4u32)?;
                            'blk_26: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l137 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l138 = s_i32_0;
                                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                                    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                                    l139 = l138;
                                    s_i32_0 = ops::i32_load(vm, 0, l136, 12u32)?;
                                    l140 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l141 = s_i32_0;
                                    ops::i32_store(vm, 0, l141, 0u32, l137)?;
                                    ops::i32_store(vm, 0, l141, 4u32, l139)?;
                                    ops::i32_store(vm, 0, l141, 8u32, l140)?;
                                    l142 = l141;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l142));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l136, 8u32)?;
                            l125 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                    'blk_27: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 22usize, l1, l16, l125, l88, host)?;
                            l143 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l143, 0u32)?;
                            l1 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l143, 4u32)?;
                            'blk_28: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l144 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l145 = s_i32_0;
                                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                                    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                                    l146 = l145;
                                    s_i32_0 = ops::i32_load(vm, 0, l143, 8u32)?;
                                    l147 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l148 = s_i32_0;
                                    ops::i32_store(vm, 0, l148, 0u32, l144)?;
                                    ops::i32_store(vm, 0, l148, 4u32, l146)?;
                                    ops::i32_store(vm, 0, l148, 8u32, l147)?;
                                    l149 = l148;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l149));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l143, 8u32)?;
                            l150 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l150, 4u32)?;
                            l151 = ops::i64_extend_i32_u(s_i32_0);
                            vm.deduct_1(host)?;
                            'blk_29: {
                                if ops::i64_ge_u(l151, 2i64) != 0 {
                                    l152 = 1114112i64;
                                    l153 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l154 = s_i32_2;
                                    ops::i64_store(vm, 0, l154, 0u32, l152)?;
                                    ops::i64_store(vm, 0, l154, 8u32, l153)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l150, 0i64, l154, host)?;
                                    l155 = 1116039i64;
                                    l156 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l157 = s_i32_1;
                                    ops::i64_store(vm, 0, l157, 0u32, l155)?;
                                    ops::i64_store(vm, 0, l157, 8u32, l156)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l157, host)?;
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            l158 = 1114112i64;
                                            l159 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l160 = s_i32_2;
                                            ops::i64_store(vm, 0, l160, 0u32, l158)?;
                                            ops::i64_store(vm, 0, l160, 8u32, l159)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l150, ops::i64_sub(l151, 1i64), l160, host)?;
                                            l161 = 1116040i64;
                                            l162 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l163 = s_i32_1;
                                            ops::i64_store(vm, 0, l163, 0u32, l161)?;
                                            ops::i64_store(vm, 0, l163, 8u32, l162)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l163, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l150, host)?;
                                }
                            }
                            l164 = s_i32_0;
                            'blk_32: {
                                if ops::i32_eqz(l164) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                    l165 = s_i32_0;
                                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                                    ops::i32_store(vm, 0, l165, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l165, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l165, 16u32, 7310593875233369923i64)?;
                                    ops::i64_store(vm, 0, l165, 24u32, 2336921123735937138i64)?;
                                    ops::i32_store8(vm, 0, l165, 32u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l165, 33u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l165, 34u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l165, 35u32, 32i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 33i32, host)?;
                                    l166 = s_i32_1;
                                    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                                    ops::i32_store(vm, 0, l166, 4u32, 17i32)?;
                                    ops::i32_store(vm, 0, l166, 8u32, 17i32)?;
                                    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l166, 16u32, 8388356062057885550i64)?;
                                    ops::i64_store(vm, 0, l166, 24u32, 7235433442196873504i64)?;
                                    ops::i32_store8(vm, 0, l166, 32u32, 32i32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                    l167 = s_i32_2;
                                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                                    ops::i32_store(vm, 0, l167, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l167, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l167, 16u32, 2327608122520986436i64)?;
                                    ops::i32_store8(vm, 0, l167, 24u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l167, 25u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l167, 26u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l167, 27u32, 103i32)?;
                                    ops::i32_store8(vm, 0, l167, 28u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l167, 29u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l167, 30u32, 109i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l166, l167, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l165, s_i32_1, host)?;
                                    let __t1 = s_i32_0;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t1);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l150, host)?;
                            l168 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 4u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l169 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l168, 8u32)?;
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
                                    s_i32_0 = l173;
                                } else {
                                    l174 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l175 = s_i32_0;
                                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                                    l176 = l175;
                                    s_i32_0 = ops::i32_load(vm, 0, l168, 8u32)?;
                                    l177 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l178 = s_i32_0;
                                    ops::i32_store(vm, 0, l178, 0u32, l174)?;
                                    ops::i32_store(vm, 0, l178, 4u32, l176)?;
                                    ops::i32_store(vm, 0, l178, 8u32, l177)?;
                                    s_i32_0 = l178;
                                }
                            }
                            l179 = s_i32_0;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l179));
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l1, l16, l64, l88, host)?;
    l180 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l180, 0u32)?;
    l181 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l180, 4u32)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l181, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
    'blk_34: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l182 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l183 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
            ops::i32_store(vm, 0, l183, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l183, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
            l184 = l183;
            s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
            l185 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l186 = s_i32_0;
            ops::i32_store(vm, 0, l186, 0u32, l182)?;
            ops::i32_store(vm, 0, l186, 4u32, l184)?;
            ops::i32_store(vm, 0, l186, 8u32, l185)?;
            l187 = l186;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l187));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l181, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 24usize, l1, s_i32_1, l88, host)?;
    l188 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l188, 0u32)?;
    l189 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l188, 4u32)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l189, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l189, 4u32)?;
    'blk_35: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l190 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l191 = s_i32_0;
            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
            ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
            l192 = l191;
            s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
            l193 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l194 = s_i32_0;
            ops::i32_store(vm, 0, l194, 0u32, l190)?;
            ops::i32_store(vm, 0, l194, 4u32, l192)?;
            ops::i32_store(vm, 0, l194, 8u32, l193)?;
            l195 = l194;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l195));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l189, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l1, s_i32_1, l88, host)?;
    l196 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l196, 0u32)?;
    l197 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l197, 4u32)?;
    'blk_36: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l198 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
            ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
            l200 = l199;
            s_i32_0 = ops::i32_load(vm, 0, l197, 8u32)?;
            l201 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l202 = s_i32_0;
            ops::i32_store(vm, 0, l202, 0u32, l198)?;
            ops::i32_store(vm, 0, l202, 4u32, l200)?;
            ops::i32_store(vm, 0, l202, 8u32, l201)?;
            l203 = l202;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l203));
        } else {
        }
    }
    l204 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l197, 8u32)?;
    l205 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l206 = s_i32_0;
    ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
    ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
    l207 = l206;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l208 = s_i32_0;
    ops::i32_store(vm, 0, l208, 0u32, l204)?;
    ops::i32_store(vm, 0, l208, 4u32, l205)?;
    ops::i32_store(vm, 0, l208, 8u32, l207)?;
    l209 = l208;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l209));
    }

    #[inline(never)]
    pub fn f_20c03c51a454(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_20c03c51a454_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a686a2b722d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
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
    let mut l53: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 32i64), host)?;
    l2 = s_i32_0;
    l3 = 1116333i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l5, host)?;
    l6 = 1114428i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l8, host)?;
    l9 = 1116315i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l11, host)?;
    l12 = 1114630i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l14, host)?;
    l15 = 1114428i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l17, host)?;
    l18 = 1116688i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l20, host)?;
    l21 = 2228427i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l23, host)?;
    l24 = 1114382i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l26, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l27 = s_i32_1;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l27, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l27, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l27, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l27, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l27, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l28 = 1114383i64;
    l29 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l30 = s_i32_1;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l30, host)?;
    l31 = 1116317i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l33, host)?;
    l34 = 1116688i64;
    l35 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l36 = s_i32_1;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l36, host)?;
    l37 = 2228427i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l39, host)?;
    l40 = 1114382i64;
    l41 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l42 = s_i32_1;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l42, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
    vm.deduct_1(host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l43, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l44 = 1114383i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l46, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l47 = 1116316i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l49, host)?;
    l50 = 1116334i64;
    l51 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l52 = s_i32_1;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l52, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    l53 = s_i32_0;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_6aaeb26bd959(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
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
            l3 = 32i64;
            l4 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_1;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l5, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l6 = 126i64;
                    l7 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l8 = s_i32_1;
                    ops::i64_store(vm, 0, l8, 0u32, l6)?;
                    ops::i64_store(vm, 0, l8, 8u32, l7)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    l9 = l0;
                    l10 = 1i32;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store8(vm, 0, l14, 4u32, l10)?;
                    ops::i32_store8(vm, 0, l14, 5u32, l11)?;
                    ops::i32_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l16 = l0;
                    l17 = 1i32;
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l21, 4u32, l17)?;
                    ops::i32_store8(vm, 0, l21, 5u32, l18)?;
                    ops::i32_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    return Ok(l22);
                } else {
                }
            }
        } else {
        }
    }
    l23 = 1114698i64;
    l24 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_2;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = 1114112i64;
    l27 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_6;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, 1i32, l25, 1i32, l1, 0i32, l28, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l31 = l30;
            l32 = 0i32;
            l33 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l31)?;
            ops::i32_store8(vm, 0, l35, 4u32, l32)?;
            ops::i32_store8(vm, 0, l35, 5u32, l33)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    l37 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l43 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l43, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        l44 = 1114695i64;
                        l45 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l46 = s_i32_2;
                        ops::i64_store(vm, 0, l46, 0u32, l44)?;
                        ops::i64_store(vm, 0, l46, 8u32, l45)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l30, l43, l46, 1i32, host)?;
                        l47 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                        l30 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l48 = l47;
                                return Ok(l48);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l47, 5u32)?;
                        l49 = s_i32_0;
                        'blk_11: {
                            if ops::i32_eqz(l49) != 0 {
                                l50 = 1114720i64;
                                l51 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l52 = s_i32_2;
                                ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l30, l43, l52, 1i32, host)?;
                                l53 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                                l30 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
                                'blk_12: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l54 = l53;
                                        return Ok(l54);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l53, 5u32)?;
                                l49 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_13: {
                            if l49 != 0 {
                                l37 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l30, l43, host)?;
                                l55 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                                l30 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                                'blk_14: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l55, 5u32)?;
                                    }
                                }
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l56 = l55;
                                        return Ok(l56);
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
            l41 = ops::i32_add(l41, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l57 = l30;
    l58 = 1i32;
    l59 = ops::i32_eqz(l37);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    l61 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, l57)?;
    ops::i32_store8(vm, 0, l62, 4u32, l58)?;
    ops::i32_store8(vm, 0, l62, 5u32, l59)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l62, 8u32, l61)?;
    l63 = l62;
    return Ok(l63);
    }

    #[inline(never)]
    pub fn f_97575159cb9b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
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
    let mut l34: i32 = 0i32;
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
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 20i64) != 0 {
            l2 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    l7 = ops::i64_sub(l1, 4i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, 16i64, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 132i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 244i32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l9 = s_i32_2;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 144i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 132i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 134i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 244i32)?;
    ops::i32_store8(vm, 0, l9, 20u32, 144i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l10 = s_i32_2;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 132i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 136i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 244i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, l10, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l11 = s_i32_2;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 144i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 132i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 135i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, l11, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l7, l1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l12, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l12, 18u32, 132i32)?;
            ops::i32_store8(vm, 0, l12, 19u32, 133i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l12, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_sub(l7, 16i64), host)?;
    l18 = s_i32_0;
    l19 = 16i64;
    l20 = 0i32;
    vm.deduct_1(host)?;
    l21 = 16i64;
    'blk_4: {
        if ops::i64_ge_u(l7, 5i64) != 0 {
            s_i64_0 = ops::i64_sub(l7, 5i64);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l22 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l22)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l21, host)?;
            l23 = ops::i32_and(s_i32_0, 255i32);
            'blk_7: {
                if ops::i32_eq(l23, 244i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l21, 2i64), host)?;
                    l24 = ops::i32_and(s_i32_0, 255i32);
                    'blk_8: {
                        if ops::i32_le_u(ops::i32_sub(l24, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l21, 1i64), host)?;
                            'blk_9: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l21, 3i64), host)?;
                                    l25 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_10: {
                                        if ops::i32_eq(l24, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l25, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l20 = 1i32;
                                            'blk_12: {
                                                if ops::i64_gt_u(l21, l19) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l19, l21, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l18, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l21 = ops::i64_add(l21, 4i64);
                                            l19 = l21;
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l21, l7, host)?;
                                            l26 = s_i64_0;
                                            'blk_13: {
                                                if ops::i64_eq(l26, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l21, l26), l7);
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l27 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l28 = s_i32_0;
                                                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                                    l29 = l28;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l30 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l30, 0u32, l27)?;
                                                    ops::i32_store(vm, 0, l30, 4u32, l29)?;
                                                    l31 = l30;
                                                    return Ok(l31);
                                                } else {
                                                }
                                            }
                                            l21 = ops::i64_add(l21, l26);
                                            continue 'blk_6;
                                        } else {
                                        }
                                    }
                                    'blk_15: {
                                        if ops::i32_eq(l24, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l25, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            l32 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l33 = s_i32_0;
                                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                            l34 = l33;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l35 = s_i32_0;
                                            ops::i32_store8(vm, 0, l35, 0u32, l32)?;
                                            ops::i32_store(vm, 0, l35, 4u32, l34)?;
                                            l36 = l35;
                                            return Ok(l36);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l21 = ops::i64_add(l21, 4i64);
                } else {
                    'blk_17: {
                        if ops::i32_eq(l23, 248i32) != 0 {
                            l21 = ops::i64_add(l21, 5i64);
                        } else {
                            'blk_18: {
                                if ops::i32_lt_u(l23, 128i32) != 0 {
                                    l21 = ops::i64_add(l21, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l21, l7, host)?;
                                    l37 = s_i64_0;
                                    'blk_19: {
                                        if ops::i64_eq(l37, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l21, l37), l7);
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
                                            l38 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                            l40 = l39;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l41 = s_i32_0;
                                            ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                                            ops::i32_store(vm, 0, l41, 4u32, l40)?;
                                            l42 = l41;
                                            return Ok(l42);
                                        } else {
                                        }
                                    }
                                    l21 = ops::i64_add(l21, l37);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    'blk_21: {
        'blk_22: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l7)) != 0 {
                break 'blk_21;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l21, host)?;
            l43 = ops::i32_and(s_i32_0, 255i32);
            'blk_23: {
                if ops::i32_eq(l43, 244i32) != 0 {
                    l44 = ops::i64_add(l21, 4i64);
                    'blk_24: {
                        if ops::i64_gt_u(l44, l7) != 0 {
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
                            return Ok(l49);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l21, 2i64), host)?;
                    l50 = ops::i32_and(s_i32_0, 255i32);
                    'blk_25: {
                        if ops::i32_le_u(ops::i32_sub(l50, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l21, 1i64), host)?;
                            'blk_26: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l21, 3i64), host)?;
                                    l51 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_27: {
                                        if ops::i32_eq(l50, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l51, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            l20 = 1i32;
                                            'blk_29: {
                                                if ops::i64_gt_u(l21, l19) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l19, l21, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l18, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l21 = l44;
                                            l19 = l21;
                                            'blk_30: {
                                                if ops::i64_ge_u(l21, l7) != 0 {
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
                                                    return Ok(l56);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l21, l7, host)?;
                                            l57 = s_i64_0;
                                            'blk_31: {
                                                if ops::i64_eq(l57, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l21, l57), l7);
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    l58 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l59 = s_i32_0;
                                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                                    l60 = l59;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l61 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l61, 0u32, l58)?;
                                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                                    l62 = l61;
                                                    return Ok(l62);
                                                } else {
                                                }
                                            }
                                            l21 = ops::i64_add(l21, l57);
                                            continue 'blk_22;
                                        } else {
                                        }
                                    }
                                    'blk_33: {
                                        if ops::i32_eq(l50, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l51, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l63 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l64 = s_i32_0;
                                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                            l65 = l64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l66 = s_i32_0;
                                            ops::i32_store8(vm, 0, l66, 0u32, l63)?;
                                            ops::i32_store(vm, 0, l66, 4u32, l65)?;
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
                    l21 = l44;
                } else {
                    'blk_35: {
                        if ops::i32_eq(l43, 248i32) != 0 {
                            l68 = ops::i64_add(l21, 5i64);
                            'blk_36: {
                                if ops::i64_gt_u(l68, l7) != 0 {
                                    l69 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                    l71 = l70;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store8(vm, 0, l72, 0u32, l69)?;
                                    ops::i32_store(vm, 0, l72, 4u32, l71)?;
                                    l73 = l72;
                                    return Ok(l73);
                                } else {
                                }
                            }
                            l21 = l68;
                        } else {
                            'blk_37: {
                                if ops::i32_lt_u(l43, 128i32) != 0 {
                                    l21 = ops::i64_add(l21, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l21, l7, host)?;
                                    l74 = s_i64_0;
                                    'blk_38: {
                                        if ops::i64_eq(l74, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l21, l74), l7);
                                        }
                                    }
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            l75 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l76 = s_i32_0;
                                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                            l77 = l76;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l78 = s_i32_0;
                                            ops::i32_store8(vm, 0, l78, 0u32, l75)?;
                                            ops::i32_store(vm, 0, l78, 4u32, l77)?;
                                            l79 = l78;
                                            return Ok(l79);
                                        } else {
                                        }
                                    }
                                    l21 = ops::i64_add(l21, l74);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_22;
            break 'blk_22;
        }
    }
    'blk_40: {
        if ops::i32_eqz(l20) != 0 {
            l80 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 16i64, l7, host)?;
            l81 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l80)?;
            ops::i32_store(vm, 0, l82, 4u32, l81)?;
            l83 = l82;
            return Ok(l83);
        } else {
        }
    }
    'blk_41: {
        if ops::i64_gt_u(l7, l19) != 0 {
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l19, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l18, s_i32_1, host)?;
        } else {
        }
    }
    l84 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l18, host)?;
    l85 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l86 = s_i32_0;
    ops::i32_store8(vm, 0, l86, 0u32, l84)?;
    ops::i32_store(vm, 0, l86, 4u32, l85)?;
    l87 = l86;
    return Ok(l87);
    }

    #[inline(never)]
    pub fn f_fb3aea01b1b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 203i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l1, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l1, 616i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l1, 2239i32);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 255i32, host)?;
            l2 = s_i32_0;
            l3 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l2)?;
            ops::i32_store(vm, 0, l4, 20u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_d1b11ed3f241(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), 5i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 260i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 262i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 263i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    l3 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                l8 = s_i32_0;
                'blk_4: {
                    if ops::i32_eq(l8, 261i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_5: {
                            if ops::i32_eq(l8, 255i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_eq(l8, 2239i32);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 255i32, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l7, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 261i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_4907ab3a3b02_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    let __t0 = l1;
    let __t1 = l0;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_4907ab3a3b02(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4907ab3a3b02_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6475fa024a46(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    l2 = l1;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l5, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l2, host)?;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_65342b9df68a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 65536i32, host)?;
            l1 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            vm.set_mapped_i32(g_map, 1usize, l1)?;
            vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l1, 65536i32))?;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l1 = s_i32_0;
    l2 = ops::i32_add(l1, l0);
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_2: {
        if ops::i32_gt_u(l2, s_i32_1) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    vm.set_mapped_i32(g_map, 1usize, l2)?;
    ops::i32_store(vm, 0, l1, 0u32, 0i32)?;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_5c8b97ad7d53(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l0 = s_i32_0;
    vm.set_mapped_i32(g_map, 2usize, 0i32)?;
    vm.set_mapped_i32(g_map, 3usize, 1i32)?;
    vm.set_mapped_i32(g_map, 4usize, 2i32)?;
    vm.set_mapped_i32(g_map, 5usize, 3i32)?;
    vm.set_mapped_i32(g_map, 6usize, 4i32)?;
    vm.set_mapped_i32(g_map, 7usize, 6i32)?;
    vm.set_mapped_i32(g_map, 8usize, 7i32)?;
    l1 = 0i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    vm.set_mapped_i32(g_map, 9usize, l3)?;
    l4 = 1i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    vm.set_mapped_i32(g_map, 10usize, l6)?;
    l7 = -1i64;
    l8 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    vm.set_mapped_i32(g_map, 11usize, l9)?;
    vm.set_mapped_i32(g_map, 12usize, 5i32)?;
    vm.set_mapped_i32(g_map, 13usize, 8i32)?;
    vm.set_mapped_i32(g_map, 14usize, 9i32)?;
    vm.set_mapped_i32(g_map, 15usize, 10i32)?;
    l10 = 0i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    vm.set_mapped_i32(g_map, 16usize, l12)?;
    l13 = 1i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    vm.set_mapped_i32(g_map, 17usize, l15)?;
    l16 = -1i64;
    l17 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    vm.set_mapped_i32(g_map, 18usize, l18)?;
    l19 = 0i64;
    l20 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    vm.set_mapped_i32(g_map, 19usize, l21)?;
    l22 = -1i64;
    l23 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    vm.set_mapped_i32(g_map, 20usize, l24)?;
    l25 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l28 = s_i32_0;
    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
    ops::i32_store(vm, 0, l28, 4u32, l27)?;
    vm.set_mapped_i32(g_map, 21usize, l28)?;
    l29 = 0i32;
    l30 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 16u32, l30)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l33 = s_i32_0;
    ops::i32_store8(vm, 0, l33, 0u32, l29)?;
    ops::i32_store(vm, 0, l33, 4u32, l32)?;
    vm.set_mapped_i32(g_map, 22usize, l33)?;
    l34 = 1i32;
    l35 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 16u32, l35)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l38 = s_i32_0;
    ops::i32_store8(vm, 0, l38, 0u32, l34)?;
    ops::i32_store(vm, 0, l38, 4u32, l37)?;
    vm.set_mapped_i32(g_map, 23usize, l38)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 24usize, -1i32)?;
    vm.set_mapped_i32(g_map, 25usize, -1i32)?;
    l39 = 0i64;
    l40 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    vm.set_mapped_i32(g_map, 26usize, l41)?;
    l42 = 8589934592i64;
    l43 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    vm.set_mapped_i32(g_map, 27usize, l44)?;
    l45 = 12884901887i64;
    l46 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    vm.set_mapped_i32(g_map, 28usize, l47)?;
    l48 = -1i64;
    l49 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    vm.set_mapped_i32(g_map, 29usize, l50)?;
    l51 = 1114112i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    vm.set_mapped_i32(g_map, 30usize, l53)?;
    l54 = 2228224i64;
    l55 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i64_store(vm, 0, l56, 0u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    vm.set_mapped_i32(g_map, 31usize, l56)?;
    l57 = 3342336i64;
    l58 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    vm.set_mapped_i32(g_map, 32usize, l59)?;
    l60 = 1116039i64;
    l61 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    vm.set_mapped_i32(g_map, 33usize, l62)?;
    l63 = 15i64;
    l64 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    vm.set_mapped_i32(g_map, 34usize, l65)?;
    l66 = 1114111i64;
    l67 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    vm.set_mapped_i32(g_map, 35usize, l68)?;
    l69 = 55296i64;
    l70 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    vm.set_mapped_i32(g_map, 36usize, l71)?;
    l72 = 57343i64;
    l73 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    vm.set_mapped_i32(g_map, 37usize, l74)?;
    vm.set_mapped_i32(g_map, 1usize, l0)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4493ee4a9aca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_c9d167a3cc69(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_167e5e154f26(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = ops::i64_extend_i32_u(l0);
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_b3cea375d804(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = ops::i64_extend_i32_u(ops::i32_and(l0, 255i32));
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_f033f11b6e28(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            l2 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i64_store(vm, 0, l5, 8u32, l3)?;
            ops::i32_store8(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i64_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store8(vm, 0, l9, 16u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_63812f0c342e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 4294967295i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_8ebf0c7a31e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 255i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store8(vm, 0, l5, 1u32, l3)?;
            ops::i32_store8(vm, 0, l5, 2u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 1u32, l7)?;
            ops::i32_store8(vm, 0, l9, 2u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_a092cf89e7f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 9223372036854775807i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
            l3 = s_i64_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i64_store(vm, 0, l5, 8u32, l3)?;
            ops::i32_store8(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i64_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store8(vm, 0, l9, 16u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_a389100af5da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 2147483647i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_f49caf54cdeb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i64_ge_s(l0, 0i64) != 0 {
            l2 = 1i32;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, l0, host)?;
            l3 = s_i64_0;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l2)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_9e345d67406c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_s(l0, 0i32) != 0 {
            l2 = 1i32;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            l3 = s_i64_0;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l2)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_4d394d56c3ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_451bc42d51ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_a623ce54693e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    'blk_1: {
        if ops::i64_ne(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_126fcf7d4bea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l0, host)?;
    l3 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_d24a29c8e7ee_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l1;
    l4 = l0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d24a29c8e7ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d24a29c8e7ee_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_879d5483db3a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_add(s_i64_0, s_i64_1);
    s_i64_1 = ops::i64_load(vm, 0, l0, 0u32)?;
    'blk_1: {
        if ops::i64_lt_u(l3, s_i64_1) != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l5 = ops::i64_add(ops::i64_add(s_i64_0, s_i64_1), l4);
    l6 = l3;
    l7 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_658d8272fa95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_sub(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i64_lt_u(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l5 = ops::i64_sub(ops::i64_sub(s_i64_0, s_i64_1), l4);
    l6 = l3;
    l7 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_b114806432b8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 4294967295i64;
    l4 = ops::i64_and(l0, l3);
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l0, 32i32, host)?;
    l5 = s_i64_0;
    l6 = ops::i64_and(l1, l3);
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l1, 32i32, host)?;
    l7 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l6, host)?;
    l8 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l7, host)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, l6, host)?;
    l10 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, l7, host)?;
    l11 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l8, 32i32, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, ops::i64_and(l9, l3), host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, ops::i64_and(l10, l3), host)?;
    l12 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, ops::i64_and(l12, l3), 32i32, host)?;
    l13 = ops::i64_or(ops::i64_and(l8, l3), s_i64_1);
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l9, 32i32, host)?;
    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l10, 32i32, host)?;
    s_i64_3 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l12, 32i32, host)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_2, s_i64_3, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l11, s_i64_1, host)?;
    l14 = s_i64_0;
    l15 = l13;
    l16 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_01c2d7f9d7b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    s_i64_0 = ops::i64_mul(s_i64_0, s_i64_1);
    s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l1, 0u32)?;
    l4 = ops::i64_add(s_i64_0, ops::i64_mul(s_i64_1, s_i64_2));
    s_i64_0 = ops::i64_load(vm, 0, l3, 0u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
    l6 = ops::i64_add(s_i64_0, l4);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_50441a3ea1f3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    l4 = l0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_50441a3ea1f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_50441a3ea1f3_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0840d20ef214_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0840d20ef214(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0840d20ef214_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e32213dd5acb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l3, 0i64) != 0 {
            s_i32_0 = ops::i64_ne(l4, 0i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host)?;
    l6 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, l4, host)?;
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l3, s_i64_1, host)?;
    l8 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
    l9 = ops::i64_or(s_i64_0, s_i64_1);
    'blk_3: {
        if ops::i64_ne(l9, 0i64) != 0 {
            l10 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l7, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l8, 0u32)?;
    l11 = ops::i64_or(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
    l12 = ops::i64_add(s_i64_0, l11);
    s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
    l13 = ops::i64_ge_u(l12, s_i64_1);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_49748d596f79(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    l4 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_7362f3f988fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l9 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_bf2fb48ee426(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l4 = s_i32_0;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_5cd122db01d4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_and(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = ops::i64_and(s_i64_0, s_i64_1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_95a5585336de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_or(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = ops::i64_or(s_i64_0, s_i64_1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_6348be1f524a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_xor(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = ops::i64_xor(s_i64_0, s_i64_1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_d0ca6cbc8bc6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = ops::i64_xor(s_i64_0, -1i64);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = ops::i64_xor(s_i64_0, -1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_5b0f332dec4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i32_eq(l1, 0i32) != 0 {
            s_i32_0 = l0;
        } else {
            'blk_2: {
                if ops::i32_lt_u(l1, 64i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l3, l1, host)?;
                    l5 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l4, l1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 64i32, l1, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l3, s_i32_2, host)?;
                    l6 = ops::i64_or(s_i64_0, s_i64_1);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l7 = s_i32_0;
                    ops::i64_store(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    s_i32_0 = l7;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l1, 64i32) != 0 {
                            l8 = 0i64;
                            l9 = l3;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l10 = s_i32_0;
                            ops::i64_store(vm, 0, l10, 0u32, l8)?;
                            ops::i64_store(vm, 0, l10, 8u32, l9)?;
                            s_i32_0 = l10;
                        } else {
                            l11 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 64i32, host)?;
                            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l3, s_i32_1, host)?;
                            l12 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l13 = s_i32_0;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = l13;
                        }
                    }
                }
            }
        }
    }
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_ee5e2a2deec5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i32_eq(l1, 0i32) != 0 {
            s_i32_0 = l0;
        } else {
            'blk_2: {
                if ops::i32_lt_u(l1, 64i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l3, l1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 64i32, l1, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l4, s_i32_2, host)?;
                    l5 = ops::i64_or(s_i64_0, s_i64_1);
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l4, l1, host)?;
                    l6 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l7 = s_i32_0;
                    ops::i64_store(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    s_i32_0 = l7;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l1, 64i32) != 0 {
                            l8 = l4;
                            l9 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l10 = s_i32_0;
                            ops::i64_store(vm, 0, l10, 0u32, l8)?;
                            ops::i64_store(vm, 0, l10, 8u32, l9)?;
                            s_i32_0 = l10;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 64i32, host)?;
                            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l4, s_i32_1, host)?;
                            l11 = s_i64_0;
                            l12 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l13 = s_i32_0;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = l13;
                        }
                    }
                }
            }
        }
    }
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_6392c815ba74(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l1, 128i32) != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_078a0d3da50f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    l2 = s_i32_0;
    l3 = ops::i32_and(l1, 127i32);
    'blk_1: {
        if ops::i32_eq(l3, 0i32) != 0 {
            s_i32_0 = l0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 128i32, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, host)?;
            l5 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l4;
            let __t1 = l5;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_078a0d3da50f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_078a0d3da50f_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c28a8614cf4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l2, 0i64) != 0 {
            s_i32_0 = ops::i32_wrap_i64(ops::i64_clz(l2));
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, 64i32, ops::i32_wrap_i64(ops::i64_clz(s_i64_1)), host)?;
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_df7ae99ccb4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l2, 0i64) != 0 {
            s_i32_0 = ops::i32_wrap_i64(ops::i64_ctz(l2));
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, 64i32, ops::i32_wrap_i64(ops::i64_ctz(s_i64_1)), host)?;
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_57a59ae1d73c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, ops::i32_wrap_i64(ops::i64_popcnt(s_i64_0)), ops::i32_wrap_i64(ops::i64_popcnt(s_i64_1)), host)?;
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_adf501fd7ced(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_u(l1, 64i32) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, s_i64_0, l1, host)?;
            s_i64_0 = ops::i64_and(s_i64_0, 1i64);
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 64i32, host)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, s_i64_0, s_i32_1, host)?;
            s_i64_0 = ops::i64_and(s_i64_0, 1i64);
        }
    }
    l3 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_27f11c69da99(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_u(l1, 64i32) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 1i64, l1, host)?;
            l3 = ops::i64_or(s_i64_0, s_i64_1);
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l6 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, 64i32, host)?;
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 1i64, s_i32_2, host)?;
            l7 = ops::i64_or(s_i64_0, s_i64_1);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_a00680d316fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l4)?;
            ops::i32_store(vm, 0, l7, 8u32, l5)?;
            ops::i32_store8(vm, 0, l7, 12u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            l11 = l0;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l9)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store8(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_3: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, 0i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l15 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l16 = s_i64_0;
            l17 = 1i32;
            s_i64_0 = ops::i64_div_u(l15, l16)?;
            l18 = s_i64_0;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i64_0 = ops::i64_rem_u(l15, l16)?;
            l22 = s_i64_0;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l17)?;
            ops::i32_store(vm, 0, l27, 4u32, l21)?;
            ops::i32_store(vm, 0, l27, 8u32, l25)?;
            ops::i32_store8(vm, 0, l27, 12u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l29 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l30 = s_i32_0;
    l31 = 127i32;
    l32 = i64::MIN;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_ge_s(l31, 0i32)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l31, host)?;
            l33 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
            l34 = ops::i64_ne(ops::i64_and(s_i64_0, l32), 0i64);
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l33, host)?;
            l35 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, 1i32, host)?;
            l36 = l35;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l38, host)?;
            l30 = s_i32_0;
            'blk_7: {
                if l34 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l30, l1, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l30, l1, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l29, l33, host)?;
                    l29 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l31, 1i32, host)?;
            l31 = s_i32_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l39 = 1i32;
    l40 = l29;
    l41 = l30;
    l42 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i32_store8(vm, 0, l43, 0u32, l39)?;
    ops::i32_store(vm, 0, l43, 4u32, l40)?;
    ops::i32_store(vm, 0, l43, 8u32, l41)?;
    ops::i32_store8(vm, 0, l43, 12u32, l42)?;
    l44 = l43;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_c00825fc708e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 12u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l7 = s_i32_0;
    ops::i32_store8(vm, 0, l7, 0u32, l4)?;
    ops::i32_store(vm, 0, l7, 4u32, l5)?;
    ops::i32_store8(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_b7baf1d803e9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 12u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l7 = s_i32_0;
    ops::i32_store8(vm, 0, l7, 0u32, l4)?;
    ops::i32_store(vm, 0, l7, 4u32, l5)?;
    ops::i32_store8(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_ce98f037f97a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
        }
    }
    l4 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_75730cc396b6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_d5a37d12018f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_d142b945f544_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d142b945f544(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d142b945f544_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_38165b4e9977(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = ops::i64_lt_s(s_i64_0, 0i64);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_89fe9b71c539(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    'blk_1: {
        if ops::i64_lt_s(l0, 0i64) != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l3 = s_i64_0;
    l4 = l2;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_60b4b51ee9ab_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = ops::i64_extend_i32_s(l0);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    return dispatch.tail_step_p_i64_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_60b4b51ee9ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_60b4b51ee9ab_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_765986c3ab42(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_ge_s(s_i64_0, 0i64) != 0 {
            l2 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l7 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_1b7182ea67f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_dfa72274294b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    'blk_1: {
        if ops::i64_lt_s(l2, 0i64) != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_2: {
        if ops::i64_eq(s_i64_0, l3) != 0 {
            l4 = 1i32;
            l5 = l2;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i64_store(vm, 0, l7, 8u32, l5)?;
            ops::i32_store8(vm, 0, l7, 16u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i64_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store8(vm, 0, l11, 16u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_8719118dd87a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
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
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l8 = s_i64_0;
    'blk_2: {
        if ops::i64_ge_s(l8, -2147483648i64) != 0 {
            s_i32_0 = ops::i64_le_s(l8, 2147483647i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l8, host)?;
            l10 = s_i32_0;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        } else {
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_7a0bb1700b63(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l3, l4) != 0 {
            s_i32_0 = ops::i64_lt_s(l3, l4);
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        }
    }
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_179eb61b2ea9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_179eb61b2ea9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_179eb61b2ea9_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fa8f8ae09d49_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l2 = s_i32_0;
    l3 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_fa8f8ae09d49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fa8f8ae09d49_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_46cd4afef186_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            l3 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l2;
            let __t1 = l3;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
        } else {
            l4 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t2 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_46cd4afef186(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_46cd4afef186_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2f0187f188b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_b45fc4e4813f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l6 = s_i64_0;
    l7 = ops::i64_ge_s(ops::i64_and(ops::i64_xor(l4, l5), ops::i64_xor(l4, l6)), 0i64);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_ec22f1389054(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l6 = s_i64_0;
    l7 = ops::i64_ge_s(ops::i64_and(ops::i64_xor(l5, l6), ops::i64_xor(l4, l5)), 0i64);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_033b7dcab0ae_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l8 = l7;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, 0i64, i64::MIN, host)?;
            l9 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l8;
            let __t1 = l9;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 7usize, __t0, __t1);
        } else {
            l10 = l7;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, -1i64, 9223372036854775807i64, host)?;
            l11 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t2 = l10;
            let __t3 = l11;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 7usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_033b7dcab0ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_033b7dcab0ae_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_31c22d459270(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_3635f16485dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l9 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
        } else {
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    l16 = 1i32;
    l17 = l15;
    l18 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l19 = s_i32_0;
    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
    ops::i32_store(vm, 0, l19, 4u32, l17)?;
    ops::i32_store8(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_4d5ae129c8f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l9 = s_i32_0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
        } else {
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    l16 = 1i32;
    l17 = l15;
    l18 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l19 = s_i32_0;
    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
    ops::i32_store(vm, 0, l19, 4u32, l17)?;
    ops::i32_store8(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_ca9846909cec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 1i32;
            l7 = l5;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l1, host)?;
                    l11 = s_i32_0;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l10)?;
                    ops::i32_store(vm, 0, l13, 4u32, l11)?;
                    ops::i32_store8(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = l13;
                } else {
                    l14 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l1, host)?;
                    l15 = s_i32_0;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i32_store8(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = l17;
                }
            }
        }
    }
    l18 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_4fcb11c87883(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l1, 128i32) != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_fdacc8c8597b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l1, 128i32) != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 0i32) != 0 {
            l8 = 1i32;
            l9 = l0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l13 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l14 = s_i64_0;
    l15 = l14;
    'blk_3: {
        if ops::i32_lt_u(l1, 64i32) != 0 {
            l16 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l13, l1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 64i32, l1, host)?;
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l14, s_i32_2, host)?;
            l17 = ops::i64_or(s_i64_0, s_i64_1);
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l15, l1, host)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l16)?;
            ops::i32_store(vm, 0, l22, 4u32, l20)?;
            ops::i32_store8(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = l22;
        } else {
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l15, 63i32, host)?;
            l23 = s_i64_0;
            'blk_4: {
                if ops::i32_eq(l1, 64i32) != 0 {
                    l24 = 1i32;
                    l25 = l14;
                    l26 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l24)?;
                    ops::i32_store(vm, 0, l30, 4u32, l28)?;
                    ops::i32_store8(vm, 0, l30, 8u32, l29)?;
                    s_i32_0 = l30;
                } else {
                    l31 = 1i32;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, 64i32, host)?;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l15, s_i32_1, host)?;
                    l32 = s_i64_0;
                    l33 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    l36 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l31)?;
                    ops::i32_store(vm, 0, l37, 4u32, l35)?;
                    ops::i32_store8(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = l37;
                }
            }
        }
    }
    l38 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_e8dfb5dceb95_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_e8dfb5dceb95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e8dfb5dceb95_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1d52d09412ed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_6a7120350e86(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_075d812c527c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_bfebf3c39110(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_gt_u(l2, 0i64) != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 0i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 1i64, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_eq(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = l0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, 0i64, l2, host)?;
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_67af27440d48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            l4 = l0;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_7a999835efd8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l2 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_d8fbbc8ebc77(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l0, 0i64) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(l0, 4294967295i64), host)?;
            l2 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l0, 32i32, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l3 = s_i32_0;
            'blk_2: {
                if ops::i32_eq(l3, 0i32) != 0 {
                    l4 = 0i32;
                    l5 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l6, 16u32, l5)?;
                    l7 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l4)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    l10 = l2;
                    l11 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l12, 16u32, l10)?;
                    ops::i32_store(vm, 0, l12, 20u32, l11)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    s_i32_0 = l14;
                }
            }
        }
    }
    l15 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_0f40370ab253(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_1: {
        if ops::i32_eq(l0, 0i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            l2 = 0i32;
            l3 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l3)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l2)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_2d37d0151a4b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = ops::i32_and(l0, 255i32);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_2d37d0151a4b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2d37d0151a4b_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_64f6ae16f379_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    l4 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(l2, 4294967295i64), host)?;
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l2, 32i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(l3, 4294967295i64), host)?;
    l7 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l3, 32i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l5)?;
    ops::i32_store(vm, 0, l9, 20u32, l6)?;
    ops::i32_store(vm, 0, l9, 24u32, l7)?;
    ops::i32_store(vm, 0, l9, 28u32, l8)?;
    l10 = l9;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l4;
    let __t1 = l10;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_64f6ae16f379(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_64f6ae16f379_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8db473972ef2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l4;
    let __t1 = l5;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_8db473972ef2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8db473972ef2_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_beebc4230884_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i64_lt_s(l0, 0i64) != 0 {
            l2 = ops::i64_sub(0i64, l0);
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
            l3 = s_i32_0;
            l4 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l5 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l4;
            let __t1 = l5;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
        } else {
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 3usize, l0, host)?;
            l6 = s_i64_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t2 = l6;
            return dispatch.tail_step_p_i64_ret_i32(c_map, 1usize, __t2);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_beebc4230884(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_beebc4230884_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9f51cd0c4bd5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(l2, 4i64) != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_gt_u(l2, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    'blk_3: {
        if ops::i64_gt_u(l2, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 1i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l8 = s_i64_0;
    'blk_4: {
        if ops::i64_gt_u(l2, 2i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 2i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l9 = s_i64_0;
    'blk_5: {
        if ops::i64_gt_u(l2, 3i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 3i64, host)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l10 = s_i64_0;
    l11 = 1i32;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l8, 32i32, host)?;
    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l10, 32i32, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, ops::i64_or(l7, s_i64_1), ops::i64_or(l9, s_i64_2), host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l13 = s_i32_0;
    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
    ops::i32_store(vm, 0, l13, 4u32, l12)?;
    l14 = l13;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_f6747987ab99(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l13 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store8(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_9eba63cf7ced_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, i64::MIN, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l9 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l10 = s_i32_0;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l10)?;
                    ops::i32_store8(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l14 = 0i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l15 = s_i32_0;
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            l16 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l17 = s_i32_0;
                            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                            ops::i32_store(vm, 0, l17, 4u32, l15)?;
                            ops::i32_store8(vm, 0, l17, 8u32, l16)?;
                            s_i32_0 = l17;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                            l18 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t0 = l18;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
                        }
                    }
                }
            }
        } else {
            l19 = l8;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t1 = l19;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
        }
    }
    l20 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
    }

    #[inline(never)]
    pub fn f_9eba63cf7ced(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9eba63cf7ced_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9ab73b62d057_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i64_store(vm, 0, l6, 8u32, l4)?;
            ops::i32_store8(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_9ab73b62d057(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9ab73b62d057_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2cb37c98bd0e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_2cb37c98bd0e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2cb37c98bd0e_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b56c6eb9e6b2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 1u32, l4)?;
            ops::i32_store8(vm, 0, l6, 2u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_b56c6eb9e6b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b56c6eb9e6b2_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a5da11d16e5a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i64_0 = ops::i64_div_u(ops::i64_extend_i32_u(s_i32_0), 5i64)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, 2i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l4 = l1;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 1i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                l9 = ops::i64_extend_i32_u(ops::i32_and(l8, 255i32));
                l10 = 0i64;
                s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                l11 = ops::i64_extend_i32_u(s_i32_0);
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l10, l11)) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l10, host)?;
                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), 6i32, host)?;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, l9, host)?;
                        l12 = s_i64_0;
                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_and(l12, 4294967295i64), host)?;
                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l3, l10, s_i32_2, host)?;
                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 7usize, l12, 32i32, host)?;
                        l9 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l10, 1i64, host)?;
                        l10 = s_i64_0;
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                'blk_6: {
                    if ops::i64_ne(l9, 0i64) != 0 {
                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l9, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l13;
    let __t1 = l14;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 10usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_a5da11d16e5a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a5da11d16e5a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fd31424232ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l3, l4) != 0 {
            l5 = -1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_gt_u(l3, l4) != 0 {
            l6 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l6);
        } else {
        }
    }
    l7 = l3;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l7, 0i64)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l7, host)?;
            l9 = s_i32_0;
            'blk_5: {
                if ops::i32_lt_u(l8, l9) != 0 {
                    l10 = -1i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l10);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_gt_u(l8, l9) != 0 {
                    l11 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l11);
                } else {
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l12 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_f23483e9a19a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i32_ne(l3, l4) != 0 {
            'blk_2: {
                if l3 != 0 {
                    s_i32_0 = -1i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
                } else {
                    s_i32_0 = l5;
                }
            }
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_c77d269a0534(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = ops::i32_lt_s(s_i32_0, 0i32);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_12fe37f9b754(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = ops::i32_le_s(s_i32_0, 0i32);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_63317674d302(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = ops::i32_gt_s(s_i32_0, 0i32);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_8f1a9dd9742c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = ops::i32_ge_s(s_i32_0, 0i32);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_c679114596bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
            l2 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l2)?;
            ops::i32_store(vm, 0, l4, 4u32, l3)?;
            s_i32_0 = l4;
        }
    }
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_9ed4d037da3c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l4 = s_i32_0;
    ops::i32_store8(vm, 0, l4, 0u32, l2)?;
    ops::i32_store(vm, 0, l4, 4u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_e3d42f374098(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_gt_u(l3, l4) != 0 {
            s_i64_0 = l3;
        } else {
            s_i64_0 = l4;
        }
    }
    l5 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l6 = s_i32_0;
    l7 = 0i64;
    l8 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l5)) != 0 {
                break 'blk_2;
            }
            'blk_4: {
                if ops::i64_lt_u(l8, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l9 = s_i64_0;
            'blk_5: {
                if ops::i64_lt_u(l8, l4) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l8, host)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l10 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l9, l10, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, l7, host)?;
            l11 = s_i64_0;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_and(l11, 4294967295i64), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l11, 32i32, host)?;
            l7 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, 1i64, host)?;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if ops::i64_ne(l7, 0i64) != 0 {
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_3bd03aaca2b7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    l7 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l8 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_lt_u(l7, l4) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l7, host)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, l6, host)?;
            l9 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l8, l9) != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l8, l9, host)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, s_i32_1, host)?;
                    l6 = 0i64;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l8, 4294967296i64, host)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, l9, host)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, s_i32_1, host)?;
                    l6 = 1i64;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l10;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t0);
    }

    #[inline(never)]
    pub fn f_3bd03aaca2b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3bd03aaca2b7_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_863c3b5cc01b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i64_eq(l4, 0i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, 0i32, s_i64_1, host)?;
    l7 = s_i32_0;
    l8 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l3)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l8, host)?;
            l9 = ops::i64_extend_i32_u(s_i32_0);
            l10 = 0i64;
            l11 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l11, l4)) != 0 {
                        break 'blk_5;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, l11, host)?;
                    l12 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, l12, host)?;
                    l13 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l11, host)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, ops::i64_extend_i32_u(s_i32_2), host)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, l10, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l13, s_i64_1, host)?;
                    l14 = s_i64_0;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_and(l14, 4294967295i64), host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l7, l12, s_i32_2, host)?;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 9usize, l14, 32i32, host)?;
                    l10 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l11, 1i64, host)?;
                    l11 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, l4, host)?;
            l15 = s_i64_0;
            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, l15, host)?;
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_2), l10, host)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l7, l15, s_i32_2, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, 1i64, host)?;
            l8 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l7, host)?;
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l16;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
    }

    #[inline(never)]
    pub fn f_863c3b5cc01b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_863c3b5cc01b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8f0bc7227c55_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l3, l4) != 0 {
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            l8 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l7;
            let __t1 = l8;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            l9 = s_i32_0;
            'blk_2: {
                if ops::i32_eq(l9, 0i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                } else {
                    'blk_3: {
                        if ops::i32_gt_s(l9, 0i32) != 0 {
                            l10 = l3;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
                            l11 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            let __t2 = l10;
                            let __t3 = l11;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t2, __t3);
                        } else {
                            l12 = l4;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l5, host)?;
                            l13 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            let __t4 = l12;
                            let __t5 = l13;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t4, __t5);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
    }

    #[inline(never)]
    pub fn f_8f0bc7227c55(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8f0bc7227c55_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4bbcad764bb7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_4bbcad764bb7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4bbcad764bb7_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5370dcb69599_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = ops::i32_ne(s_i32_0, s_i32_1);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    l4 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_5370dcb69599(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5370dcb69599_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1b49964b581e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 0i32) != 0 {
            l4 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    l5 = l3;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l5, 0i64)) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l5, host)?;
            l7 = s_i32_0;
            'blk_4: {
                if ops::i32_gt_u(l6, l7) != 0 {
                    l8 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l8);
                } else {
                }
            }
            'blk_5: {
                if ops::i32_lt_u(l6, l7) != 0 {
                    l9 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l9);
                } else {
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l10 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_3541d3f7f521(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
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
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_s(l3, 0i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l3, 0i32) != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l17 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_eq(l17, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, 0i64, host)?;
            l18 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l16, host)?;
            l19 = s_i32_0;
            l20 = 0i64;
            l21 = l16;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l21, 0i64)) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l21, 1i64, host)?;
                    l21 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l20, 32i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l21, host)?;
                    l22 = ops::i64_or(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                    s_i64_2 = ops::i64_div_u(l22, l18)?;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l19, l21, s_i32_2, host)?;
                    s_i64_0 = ops::i64_rem_u(l22, l18)?;
                    l20 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            'blk_6: {
                if ops::i64_eq(l20, 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    s_i32_0 = l23;
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l20, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l25, 16u32, l24)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l19, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l27 = s_i32_0;
            l28 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l27)?;
            ops::i32_store(vm, 0, l29, 4u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l16, host)?;
    l31 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l17, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, s_i64_1, host)?;
    l32 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l16, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, 32i32, ops::i32_clz(l33), host)?;
    l34 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l16, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, s_i64_0, 32i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, l34, host)?;
    l35 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l35, 0i64)) != 0 {
                break 'blk_7;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l35, 1i64, host)?;
            l35 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 14usize, l35, 5i32, host)?;
            l36 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_and(l35, 31i64), host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l36, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l37, host)?;
            l38 = ops::i32_and(s_i32_0, 1i32);
            l39 = l38;
            l40 = 0i64;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_le_u(l40, l17)) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l32, l40, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l41, 31i32, host)?;
                    l42 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, ops::i32_and(l41, 2147483647i32), 1i32, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l32, l40, ops::i32_or(s_i32_2, l39), host)?;
                    l39 = l42;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l40, 1i64, host)?;
                    l40 = s_i64_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l32, l1, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l43 = 0i64;
                    l44 = 0i64;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l44, l17)) != 0 {
                                break 'blk_12;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l32, l44, host)?;
                            l45 = ops::i64_extend_i32_u(s_i32_0);
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l44, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, ops::i64_extend_i32_u(s_i32_0), l43, host)?;
                            l46 = s_i64_0;
                            'blk_14: {
                                if ops::i64_ge_u(l45, l46) != 0 {
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l45, l46, host)?;
                                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l32, l44, s_i32_2, host)?;
                                    l43 = 0i64;
                                } else {
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l45, 4294967296i64, host)?;
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_2, l46, host)?;
                                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l32, l44, s_i32_2, host)?;
                                    l43 = 1i64;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l44, 1i64, host)?;
                            l44 = s_i64_0;
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l32, l17, host)?;
                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_2), l43, host)?;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l32, l17, s_i32_2, host)?;
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l31, l36, host)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, 1i32, l37, host)?;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l31, l36, ops::i32_or(s_i32_2, s_i32_3), host)?;
                } else {
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l31, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, l47)?;
    ops::i32_store(vm, 0, l49, 4u32, l48)?;
    l50 = l49;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_b45a4dffbb10(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l8 = s_i32_0;
    l9 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l10 = s_i32_0;
    l11 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l12 = s_i32_0;
    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
    ops::i32_store(vm, 0, l12, 4u32, l10)?;
    ops::i32_store8(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_17b3deb46881(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l8 = s_i32_0;
    l9 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l10 = s_i32_0;
    l11 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l12 = s_i32_0;
    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
    ops::i32_store(vm, 0, l12, 4u32, l10)?;
    ops::i32_store8(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_358dc34d99d0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 1i32;
            l11 = l5;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_f88786f70ec7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            if ops::i32_eqz(ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l5 = s_i32_0;
            l3 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l4 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = 0i32;
    l7 = l3;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l6;
    let __t1 = l7;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_f88786f70ec7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f88786f70ec7_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_49033e40bb0b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_ed3f91e23729(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_b55aee4172f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l3);
    }

}
