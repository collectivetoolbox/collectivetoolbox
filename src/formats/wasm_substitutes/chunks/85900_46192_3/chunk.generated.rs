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

//! Generated native Rust WebAssembly substitute chunk `85900_46192_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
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

    #[inline(never)]
    pub fn f_b630888d216e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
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
            l13 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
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
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l2, l5, l7, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l19)?;
            ops::i32_store(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l22)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            'blk_4: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l28 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l33 = s_i32_1;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 7956017139123711557i64)?;
                    ops::i32_store8(vm, 0, l33, 24u32, 103i32)?;
                    ops::i32_store8(vm, 0, l33, 25u32, 45i32)?;
                    ops::i32_store8(vm, 0, l33, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l33, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l33, 28u32, 117i32)?;
                    ops::i32_store8(vm, 0, l33, 29u32, 116i32)?;
                    ops::i32_store8(vm, 0, l33, 30u32, 105i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
                    l34 = s_i32_2;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 8243107278864016750i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l34, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l34, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l34, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l34, 28u32, 32i32)?;
                    ops::i32_store8(vm, 0, l34, 29u32, 39i32)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l33, l34, host)?;
                    l35 = s_i32_1;
                    l36 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l37, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l37, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l37, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l37, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l37, 20u32, 32i32)?;
                    l38 = l37;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l5, l6, host)?;
                    l39 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 8749489599638890784i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l40, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l40, 27u32, 108i32)?;
                    ops::i32_store8(vm, 0, l40, 28u32, 111i32)?;
                    ops::i32_store8(vm, 0, l40, 29u32, 119i32)?;
                    ops::i32_store8(vm, 0, l40, 30u32, 101i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l41 = s_i32_2;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l41, 16u32, 7306080439996325988i64)?;
                    ops::i32_store8(vm, 0, l41, 24u32, 32i32)?;
                    ops::i32_store8(vm, 0, l41, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l41, 26u32, 32i32)?;
                    ops::i32_store8(vm, 0, l41, 27u32, 114i32)?;
                    ops::i32_store8(vm, 0, l41, 28u32, 111i32)?;
                    ops::i32_store8(vm, 0, l41, 29u32, 117i32)?;
                    ops::i32_store8(vm, 0, l41, 30u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l42 = s_i32_3;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l42, 16u32, 8747238843501342313i64)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l41, l42, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l40, s_i32_2, host)?;
                    l43 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l44 = s_i32_1;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l44, 16u32, l35)?;
                    ops::i32_store(vm, 0, l44, 20u32, l36)?;
                    ops::i32_store(vm, 0, l44, 24u32, l38)?;
                    ops::i32_store(vm, 0, l44, 28u32, l39)?;
                    ops::i32_store(vm, 0, l44, 32u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l32, l44, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l28)?;
                    ops::i32_store(vm, 0, l46, 4u32, l30)?;
                    ops::i32_store(vm, 0, l46, 8u32, l31)?;
                    ops::i32_store(vm, 0, l46, 12u32, l45)?;
                    l47 = l46;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l47);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l49 = s_i32_1;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l49, 24u32, 39i32)?;
            l50 = l49;
            l51 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l52 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l52, 16u32, 39i32)?;
            l53 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l54, 16u32, l50)?;
            ops::i32_store(vm, 0, l54, 20u32, l51)?;
            ops::i32_store(vm, 0, l54, 24u32, l53)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l48, l54, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i64_4 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_4), 1i64, host)?;
            s_i64_3 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l27, s_i64_4, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 10usize, s_i32_0, l5, l6, s_i64_3, ops::i64_extend_i32_u(s_i32_4), host)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l59 = s_i32_0;
                    l60 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store8(vm, 0, l61, 0u32, l56)?;
                    ops::i32_store(vm, 0, l61, 4u32, l58)?;
                    ops::i32_store(vm, 0, l61, 8u32, l59)?;
                    ops::i32_store(vm, 0, l61, 12u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l62);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, s_i64_0, 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 13usize, s_i64_0, host)?;
    l63 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l63, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l63, s_i32_1, host)?;
    l64 = l26;
    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
    l65 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
    l66 = s_i32_0;
    l67 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l67, l66) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l65, ops::i32_mul(l67, 4i32)), 0u32)?;
            l68 = s_i32_0;
            'blk_8: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l63, l68, host)?;
            }
            l67 = ops::i32_add(l67, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l63, s_i32_1, host)?;
    l69 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l63, host)?;
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
    l71 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    l73 = l72;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i32_store8(vm, 0, l74, 0u32, l69)?;
    ops::i32_store(vm, 0, l74, 4u32, l70)?;
    ops::i32_store(vm, 0, l74, 8u32, l71)?;
    ops::i32_store(vm, 0, l74, 12u32, l73)?;
    l75 = l74;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_4620b53be83a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l3, l4, l5, 0i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 1u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    l12 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store(vm, 0, l14, 4u32, l11)?;
                    ops::i32_store(vm, 0, l14, 8u32, l12)?;
                    ops::i32_store(vm, 0, l14, 12u32, l13)?;
                    l15 = l14;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
                } else {
                }
            }
            l16 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l17 = s_i32_0;
            l18 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
            ops::i32_store(vm, 0, l21, 4u32, l17)?;
            ops::i32_store(vm, 0, l21, 8u32, l18)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, l5, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 1u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l24 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    l27 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                    ops::i32_store(vm, 0, l29, 4u32, l26)?;
                    ops::i32_store(vm, 0, l29, 8u32, l27)?;
                    ops::i32_store(vm, 0, l29, 12u32, l28)?;
                    l30 = l29;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_2;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l32 = s_i32_3;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 7596482355991768096i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 8391086180584809844i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 6998707544847053409i64)?;
            ops::i32_store8(vm, 0, l32, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l32, 49u32, 32i32)?;
            l33 = l32;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l4, l5, host)?;
            l34 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l35 = s_i32_3;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 16u32, l33)?;
            ops::i32_store(vm, 0, l35, 20u32, l34)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l31, l35, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, s_i32_2, l6, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l36, 12u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l37)?;
                    ops::i32_store(vm, 0, l42, 4u32, l39)?;
                    ops::i32_store(vm, 0, l42, 8u32, l40)?;
                    ops::i32_store(vm, 0, l42, 12u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 6i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
            l45 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l45, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l45, s_i32_1, host)?;
            l46 = l44;
            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l48 = s_i32_0;
            l49 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l49, l48) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l47, ops::i32_mul(l49, 4i32)), 0u32)?;
                    l50 = s_i32_0;
                    'blk_8: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l45, l50, host)?;
                    }
                    l49 = ops::i32_add(l49, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l45, s_i32_1, host)?;
            l51 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l45, host)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l51)?;
            ops::i32_store(vm, 0, l56, 4u32, l52)?;
            ops::i32_store(vm, 0, l56, 8u32, l53)?;
            ops::i32_store(vm, 0, l56, 12u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l3, 0i32, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l59 = l0;
            l60 = l1;
            l61 = l4;
            l62 = l5;
            l63 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t0 = l59;
            let __t1 = l60;
            let __t2 = l61;
            let __t3 = l62;
            let __t4 = l63;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_ret_i32(c_map, 14usize, __t0, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l64 = s_i32_1;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l64, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l64, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l3, l64, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l70 = s_i32_1;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l70, 16u32, 6998705345823272521i64)?;
            ops::i64_store(vm, 0, l70, 24u32, 8319678402616258414i64)?;
            ops::i64_store(vm, 0, l70, 32u32, 7308895194176254496i64)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l70, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l70, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l70, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l70, 43u32, 108i32)?;
            ops::i32_store8(vm, 0, l70, 44u32, 108i32)?;
            ops::i32_store8(vm, 0, l70, 45u32, 32i32)?;
            ops::i32_store8(vm, 0, l70, 46u32, 39i32)?;
            l71 = l70;
            l72 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l73 = s_i32_1;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l73, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l73, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l73, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l73, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l73, 20u32, 32i32)?;
            l74 = l73;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l4, l5, host)?;
            l75 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l76 = s_i32_1;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l76, 16u32, 8315736661801919008i64)?;
            ops::i64_store(vm, 0, l76, 24u32, 7449363159022793760i64)?;
            ops::i64_store(vm, 0, l76, 32u32, 7305999934134702693i64)?;
            ops::i32_store8(vm, 0, l76, 40u32, 99i32)?;
            ops::i32_store8(vm, 0, l76, 41u32, 108i32)?;
            ops::i32_store8(vm, 0, l76, 42u32, 97i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l77 = s_i32_2;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l77, 16u32, 7165064418494014834i64)?;
            ops::i64_store(vm, 0, l77, 24u32, 7234308641667443809i64)?;
            ops::i64_store(vm, 0, l77, 32u32, 7308895194176254496i64)?;
            ops::i32_store8(vm, 0, l77, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l77, 41u32, 119i32)?;
            ops::i32_store8(vm, 0, l77, 42u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l76, l77, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l78 = s_i32_2;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l78, 16u32, 8317708033448765556i64)?;
            ops::i64_store(vm, 0, l78, 24u32, 6072350091026767988i64)?;
            ops::i64_store(vm, 0, l78, 32u32, 7020615042723631701i64)?;
            ops::i32_store8(vm, 0, l78, 40u32, 109i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l79 = s_i32_3;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l79, 16u32, 2316871309182647909i64)?;
            ops::i64_store(vm, 0, l79, 24u32, 7306916072670654057i64)?;
            ops::i32_store8(vm, 0, l79, 32u32, 76i32)?;
            ops::i32_store8(vm, 0, l79, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l79, 34u32, 51i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l78, l79, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_1, s_i32_2, host)?;
            l80 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l81 = s_i32_1;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l81, 16u32, l71)?;
            ops::i32_store(vm, 0, l81, 20u32, l72)?;
            ops::i32_store(vm, 0, l81, 24u32, l74)?;
            ops::i32_store(vm, 0, l81, 28u32, l75)?;
            ops::i32_store(vm, 0, l81, 32u32, l80)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l81, host)?;
            l82 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store8(vm, 0, l83, 0u32, l65)?;
            ops::i32_store(vm, 0, l83, 4u32, l67)?;
            ops::i32_store(vm, 0, l83, 8u32, l68)?;
            ops::i32_store(vm, 0, l83, 12u32, l82)?;
            l84 = l83;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l84));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l3, 47i32, host)?;
    l85 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l86 = s_i32_1;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l86, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l86, 17u32, 99i32)?;
            ops::i32_store8(vm, 0, l86, 18u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l3, l86, host)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l88, 47i32, host)?;
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l90 = l0;
                            l91 = l1;
                            l92 = l2;
                            l93 = l3;
                            l94 = l88;
                            l95 = l4;
                            l96 = l5;
                            l97 = l6;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            let __t5 = l90;
                            let __t6 = l91;
                            let __t7 = l92;
                            let __t8 = l93;
                            let __t9 = l94;
                            let __t10 = l95;
                            let __t11 = l96;
                            let __t12 = l97;
                            return dispatch.tail_step_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(c_map, 19usize, __t5, __t6, __t7, __t8, __t9, __t10, __t11, __t12);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 20usize, l3, l4, l5, host)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    l101 = l100;
                    l102 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                    l103 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store8(vm, 0, l104, 0u32, l99)?;
                    ops::i32_store(vm, 0, l104, 4u32, l101)?;
                    ops::i32_store(vm, 0, l104, 8u32, l102)?;
                    ops::i32_store(vm, 0, l104, 12u32, l103)?;
                    l105 = l104;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l105));
                } else {
                }
            }
            l106 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
            l107 = s_i32_0;
            l108 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            l110 = l109;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store8(vm, 0, l111, 0u32, l106)?;
            ops::i32_store(vm, 0, l111, 4u32, l107)?;
            ops::i32_store(vm, 0, l111, 8u32, l108)?;
            ops::i32_store(vm, 0, l111, 12u32, l110)?;
            l112 = l111;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l112));
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l113 = s_i32_3;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l113, 16u32, 2334393381065944946i64)?;
    ops::i32_store8(vm, 0, l113, 24u32, 99i32)?;
    ops::i32_store8(vm, 0, l113, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l113, 26u32, 108i32)?;
    ops::i32_store8(vm, 0, l113, 27u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 21usize, l3, l4, l5, l113, host)?;
    l114 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l114, 4u32)?;
    'blk_15: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l115 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            l117 = l116;
            l118 = l1;
            l119 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store8(vm, 0, l120, 0u32, l115)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l120, 4u32, l117)?;
            ops::i32_store(vm, 0, l120, 8u32, l118)?;
            ops::i32_store(vm, 0, l120, 12u32, l119)?;
            l121 = l120;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l121));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, s_i32_0, l3, host)?;
    l122 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l123 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            l125 = l124;
            vm.deduct_1(host)?;
            l126 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l128 = s_i32_1;
            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
            ops::i32_store(vm, 0, l128, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l128, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l128, 16u32, 2336936577129475669i64)?;
            ops::i64_store(vm, 0, l128, 24u32, 2334393381065944946i64)?;
            ops::i32_store8(vm, 0, l128, 32u32, 39i32)?;
            l129 = l128;
            l130 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l131 = s_i32_1;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l131, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l131, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l131, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l131, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l131, 20u32, 32i32)?;
            l132 = l131;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l4, l5, host)?;
            l133 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l134 = s_i32_1;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l134, 16u32, l129)?;
            ops::i32_store(vm, 0, l134, 20u32, l130)?;
            ops::i32_store(vm, 0, l134, 24u32, l132)?;
            ops::i32_store(vm, 0, l134, 28u32, l133)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l127, l134, host)?;
            l135 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i32_store8(vm, 0, l136, 0u32, l123)?;
            ops::i32_store(vm, 0, l136, 4u32, l125)?;
            ops::i32_store(vm, 0, l136, 8u32, l126)?;
            ops::i32_store(vm, 0, l136, 12u32, l135)?;
            l137 = l136;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 23usize, l0, l1, l2, l4, l6, host)?;
    l138 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l139 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            l141 = l140;
            s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
            l142 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l138, 12u32)?;
            l143 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l144 = s_i32_0;
            ops::i32_store8(vm, 0, l144, 0u32, l139)?;
            ops::i32_store(vm, 0, l144, 4u32, l141)?;
            ops::i32_store(vm, 0, l144, 8u32, l142)?;
            ops::i32_store(vm, 0, l144, 12u32, l143)?;
            l145 = l144;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l145));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 16u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l147 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
            ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l148 = s_i32_1;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l148, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l148, 24u32, 39i32)?;
            l149 = l148;
            l150 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l151 = s_i32_1;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l151, 16u32, 39i32)?;
            l152 = l151;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l153 = s_i32_1;
            ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
            ops::i32_store(vm, 0, l153, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l153, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l153, 16u32, l149)?;
            ops::i32_store(vm, 0, l153, 20u32, l150)?;
            ops::i32_store(vm, 0, l153, 24u32, l152)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l147, l153, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l122, 8u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l146, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 24usize, s_i32_0, l4, l5, s_i64_3, ops::i64_extend_i32_u(s_i32_4), host)?;
            l154 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l154, 4u32)?;
            'blk_19: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l155 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l156 = s_i32_0;
                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                    ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                    l157 = l156;
                    s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
                    l158 = s_i32_0;
                    l159 = l154;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store8(vm, 0, l160, 0u32, l155)?;
                    ops::i32_store(vm, 0, l160, 4u32, l157)?;
                    ops::i32_store(vm, 0, l160, 8u32, l158)?;
                    ops::i32_store(vm, 0, l160, 12u32, l159)?;
                    l161 = l160;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l161));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
    l162 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l162, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l162, s_i32_1, host)?;
    l163 = l146;
    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
    l164 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
    l165 = s_i32_0;
    l166 = 0i32;
    'blk_20: {
        'blk_21: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l166, l165) != 0 {
                break 'blk_20;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l164, ops::i32_mul(l166, 4i32)), 0u32)?;
            l167 = s_i32_0;
            'blk_22: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l162, l167, host)?;
            }
            l166 = ops::i32_add(l166, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l162, s_i32_1, host)?;
    l168 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l162, host)?;
    l169 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
    l170 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l171 = s_i32_0;
    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
    l172 = l171;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l173 = s_i32_0;
    ops::i32_store8(vm, 0, l173, 0u32, l168)?;
    ops::i32_store(vm, 0, l173, 4u32, l169)?;
    ops::i32_store(vm, 0, l173, 8u32, l170)?;
    ops::i32_store(vm, 0, l173, 12u32, l172)?;
    l174 = l173;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l174));
    }

    #[inline(never)]
    pub fn f_4620b53be83a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4620b53be83a_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1345aab0541b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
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
    let mut l307: i64 = 0i64;
    let mut l308: i32 = 0i32;
    let mut l309: i64 = 0i64;
    let mut l310: i64 = 0i64;
    let mut l311: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, 0i64, 0i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l4, 16u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l10 = s_i32_0;
            vm.memory_copy(0, 0, l10, l8, 28i32, host)?;
            ops::i64_store(vm, 0, l10, 0u32, l9)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l4, 24u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l5)?;
            ops::i32_store(vm, 0, l13, 4u32, l7)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 16u32)?;
    l15 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = l1;
            l20 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l21 = s_i32_0;
            vm.memory_copy(0, 0, l21, l19, 28i32, host)?;
            ops::i64_store(vm, 0, l21, 0u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 8319104478871053600i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 8462094513222872937i64)?;
            ops::i32_store8(vm, 0, l23, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l23, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l23, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l23, 43u32, 69i32)?;
            ops::i32_store8(vm, 0, l23, 44u32, 79i32)?;
            ops::i32_store8(vm, 0, l23, 45u32, 70i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l16)?;
            ops::i32_store(vm, 0, l25, 4u32, l18)?;
            ops::i32_store(vm, 0, l25, 8u32, l22)?;
            ops::i32_store(vm, 0, l25, 12u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l15, host)?;
    l27 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l15, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l1, s_i64_1, 0i32, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    l29 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l27, 24u32)?;
    l30 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l27, 32u32)?;
    l31 = s_i64_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l32 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l33 = s_i32_0;
            l34 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l32)?;
            ops::i32_store(vm, 0, l37, 4u32, l33)?;
            ops::i32_store(vm, 0, l37, 8u32, l34)?;
            ops::i32_store(vm, 0, l37, 12u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            l42 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l44, 24u32, 7883951805416105061i64)?;
            ops::i64_store(vm, 0, l44, 32u32, 7307221376650540137i64)?;
            ops::i32_store8(vm, 0, l44, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l44, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l44, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l45 = s_i32_2;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7598543875853023333i64)?;
            ops::i64_store(vm, 0, l45, 24u32, 7286951059533098607i64)?;
            ops::i64_store(vm, 0, l45, 32u32, 2334102057442963576i64)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l45, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l45, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l45, 42u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l44, l45, host)?;
            l46 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l30, l31, host)?;
            l47 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l48 = s_i32_1;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l48, 16u32, l46)?;
            ops::i32_store(vm, 0, l48, 20u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l43, l48, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store8(vm, 0, l50, 0u32, l39)?;
            ops::i32_store(vm, 0, l50, 4u32, l41)?;
            ops::i32_store(vm, 0, l50, 8u32, l42)?;
            ops::i32_store(vm, 0, l50, 12u32, l49)?;
            l51 = l50;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l51));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l52 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l53 = s_i32_1;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l53, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l53, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l53, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l53, 19u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l53, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l54 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 1i32, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l56, 16u32, l55)?;
            l57 = l56;
            l58 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l54)?;
            ops::i32_store(vm, 0, l61, 4u32, l57)?;
            ops::i32_store(vm, 0, l61, 8u32, l58)?;
            ops::i32_store(vm, 0, l61, 12u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            vm.deduct_1(host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l63 = s_i32_1;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l63, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l63, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l63, 18u32, 108i32)?;
    ops::i32_store8(vm, 0, l63, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l63, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l63, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l64 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 0i32, host)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l66, 16u32, l65)?;
            l67 = l66;
            l68 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l69 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l64)?;
            ops::i32_store(vm, 0, l71, 4u32, l67)?;
            ops::i32_store(vm, 0, l71, 8u32, l68)?;
            ops::i32_store(vm, 0, l71, 12u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l73 = s_i32_1;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l73, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l73, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l73, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l73, 19u32, 97i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l73, 20u32, 107i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l73, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l74 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 16u32, l75)?;
            l77 = l76;
            l78 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            l80 = l79;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store8(vm, 0, l81, 0u32, l74)?;
            ops::i32_store(vm, 0, l81, 4u32, l77)?;
            ops::i32_store(vm, 0, l81, 8u32, l78)?;
            ops::i32_store(vm, 0, l81, 12u32, l80)?;
            l82 = l81;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l83 = s_i32_1;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l83, 16u32, 7310870969309884259i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l83, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l84 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l86, 16u32, l85)?;
            l87 = l86;
            l88 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l84)?;
            ops::i32_store(vm, 0, l91, 4u32, l87)?;
            ops::i32_store(vm, 0, l91, 8u32, l88)?;
            ops::i32_store(vm, 0, l91, 12u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l92));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l93 = s_i32_1;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l93, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l93, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l93, 18u32, 112i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l93, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l94 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l96, 16u32, l95)?;
            l97 = l96;
            l98 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store8(vm, 0, l101, 0u32, l94)?;
            ops::i32_store(vm, 0, l101, 4u32, l97)?;
            ops::i32_store(vm, 0, l101, 8u32, l98)?;
            ops::i32_store(vm, 0, l101, 12u32, l100)?;
            vm.deduct_1(host)?;
            l102 = l101;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l102));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l103 = s_i32_1;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l103, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l103, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l103, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l103, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l103, 20u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l103, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l104 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l105 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 16u32, l105)?;
            l107 = l106;
            vm.deduct_1(host)?;
            l108 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            l110 = l109;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store8(vm, 0, l111, 0u32, l104)?;
            ops::i32_store(vm, 0, l111, 4u32, l107)?;
            ops::i32_store(vm, 0, l111, 8u32, l108)?;
            ops::i32_store(vm, 0, l111, 12u32, l110)?;
            l112 = l111;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l112));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l113 = s_i32_1;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l113, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l113, 17u32, 117i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l113, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l113, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l114 = s_i32_1;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l114, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l114, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l114, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l114, 19u32, 117i32)?;
            ops::i32_store8(vm, 0, l114, 20u32, 99i32)?;
            ops::i32_store8(vm, 0, l114, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l114, host)?;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l115 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            l117 = l116;
            l118 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l120 = s_i32_1;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l120, 16u32, 39i32)?;
            l121 = l120;
            l122 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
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
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l30, l31, host)?;
            l125 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l126 = s_i32_1;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l126, 16u32, 8749489599638890784i64)?;
            ops::i64_store(vm, 0, l126, 24u32, 7234319696884687136i64)?;
            ops::i64_store(vm, 0, l126, 32u32, 8459008514595250464i64)?;
            ops::i64_store(vm, 0, l126, 40u32, 7791350979342919020i64)?;
            ops::i32_store8(vm, 0, l126, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l126, 49u32, 118i32)?;
            ops::i32_store8(vm, 0, l126, 50u32, 101i32)?;
            ops::i32_store8(vm, 0, l126, 51u32, 108i32)?;
            l127 = l126;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l128 = s_i32_1;
            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
            ops::i32_store(vm, 0, l128, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l128, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l128, 16u32, l121)?;
            ops::i32_store(vm, 0, l128, 20u32, l122)?;
            ops::i32_store(vm, 0, l128, 24u32, l124)?;
            ops::i32_store(vm, 0, l128, 28u32, l125)?;
            ops::i32_store(vm, 0, l128, 32u32, l127)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l119, l128, host)?;
            l129 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store8(vm, 0, l130, 0u32, l115)?;
            ops::i32_store(vm, 0, l130, 4u32, l117)?;
            ops::i32_store(vm, 0, l130, 8u32, l118)?;
            ops::i32_store(vm, 0, l130, 12u32, l129)?;
            l131 = l130;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l131));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l132 = s_i32_1;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l132, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l132, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l132, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l132, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l132, 19u32, 102i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l132, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l133 = s_i32_1;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l133, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l133, 17u32, 108i32)?;
            ops::i32_store8(vm, 0, l133, 18u32, 115i32)?;
            ops::i32_store8(vm, 0, l133, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l133, host)?;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            l134 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l135 = s_i32_0;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            l136 = l135;
            l137 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l139 = s_i32_1;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l139, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l139, 16u32, 8386658464824651349i64)?;
            ops::i32_store8(vm, 0, l139, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l139, 25u32, 100i32)?;
            ops::i32_store8(vm, 0, l139, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l139, 27u32, 39i32)?;
            l140 = l139;
            l141 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
            l142 = s_i32_1;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l142, 16u32, 7235441220371030055i64)?;
            ops::i64_store(vm, 0, l142, 24u32, 6998637141738070117i64)?;
            ops::i32_store8(vm, 0, l142, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l142, 33u32, 32i32)?;
            l143 = l142;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l30, l31, host)?;
            l144 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l145 = s_i32_1;
            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
            ops::i32_store(vm, 0, l145, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l145, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l145, 16u32, l140)?;
            ops::i32_store(vm, 0, l145, 20u32, l141)?;
            ops::i32_store(vm, 0, l145, 24u32, l143)?;
            ops::i32_store(vm, 0, l145, 28u32, l144)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l138, l145, host)?;
            l146 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l147 = s_i32_0;
            ops::i32_store8(vm, 0, l147, 0u32, l134)?;
            ops::i32_store(vm, 0, l147, 4u32, l136)?;
            ops::i32_store(vm, 0, l147, 8u32, l137)?;
            ops::i32_store(vm, 0, l147, 12u32, l146)?;
            l148 = l147;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l148));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l149 = s_i32_1;
    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
    ops::i32_store(vm, 0, l149, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l149, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l149, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l149, 17u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l149, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l150 = s_i32_1;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l150, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l150, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l150, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l150, 18u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l150, host)?;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l151 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l152 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            l153 = l152;
            l154 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l155 = s_i32_0;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l156 = s_i32_1;
            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
            ops::i32_store(vm, 0, l156, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l156, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l156, 16u32, 39i32)?;
            l157 = l156;
            l158 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l159 = s_i32_1;
            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
            ops::i32_store(vm, 0, l159, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l159, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l159, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l159, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l159, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l159, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l159, 20u32, 32i32)?;
            l160 = l159;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l30, l31, host)?;
            l161 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l162 = s_i32_1;
            ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
            ops::i32_store(vm, 0, l162, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l162, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l162, 16u32, 8749489599638890784i64)?;
            ops::i64_store(vm, 0, l162, 24u32, 7234319696884687136i64)?;
            ops::i64_store(vm, 0, l162, 32u32, 8459008514595250464i64)?;
            ops::i64_store(vm, 0, l162, 40u32, 7306071583668331884i64)?;
            ops::i32_store8(vm, 0, l162, 48u32, 114i32)?;
            l163 = l162;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l164 = s_i32_1;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l164, 16u32, l157)?;
            ops::i32_store(vm, 0, l164, 20u32, l158)?;
            ops::i32_store(vm, 0, l164, 24u32, l160)?;
            ops::i32_store(vm, 0, l164, 28u32, l161)?;
            ops::i32_store(vm, 0, l164, 32u32, l163)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l155, l164, host)?;
            l165 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l166 = s_i32_0;
            ops::i32_store8(vm, 0, l166, 0u32, l151)?;
            ops::i32_store(vm, 0, l166, 4u32, l153)?;
            ops::i32_store(vm, 0, l166, 8u32, l154)?;
            ops::i32_store(vm, 0, l166, 12u32, l165)?;
            l167 = l166;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l167));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l168 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
    ops::i32_store(vm, 0, l168, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l168, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l168, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l168, 17u32, 102i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l168, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l169 = l0;
            l170 = l28;
            l171 = l15;
            l172 = l30;
            l173 = l31;
            l174 = l2;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            let __t0 = l169;
            let __t1 = l170;
            let __t2 = l171;
            let __t3 = l172;
            let __t4 = l173;
            let __t5 = l174;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 13usize, __t0, __t1, __t2, __t3, __t4, __t5);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l175 = s_i32_1;
    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
    ops::i32_store(vm, 0, l175, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l175, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l175, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l175, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l175, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l175, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l175, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l175, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l176 = l0;
            l177 = l28;
            l178 = l15;
            l179 = l30;
            l180 = l31;
            l181 = l2;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            let __t6 = l176;
            let __t7 = l177;
            let __t8 = l178;
            let __t9 = l179;
            let __t10 = l180;
            let __t11 = l181;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 14usize, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l182 = s_i32_1;
    ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
    ops::i32_store(vm, 0, l182, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l182, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l182, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l182, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l182, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l182, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l182, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l182, 21u32, 99i32)?;
    ops::i32_store8(vm, 0, l182, 22u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l182, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l183 = l0;
            l184 = l28;
            l185 = l15;
            l186 = l30;
            l187 = l31;
            l188 = l2;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            let __t12 = l183;
            let __t13 = l184;
            let __t14 = l185;
            let __t15 = l186;
            let __t16 = l187;
            let __t17 = l188;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 15usize, __t12, __t13, __t14, __t15, __t16, __t17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 16usize, l0, l28, l15, l52, l30, l31, l2, host)?;
    l189 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l189, 0u32)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 1u32)?;
            l190 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
            l191 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
            l192 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l189, 12u32)?;
            l193 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l194 = s_i32_0;
            ops::i32_store8(vm, 0, l194, 0u32, l190)?;
            ops::i32_store(vm, 0, l194, 4u32, l191)?;
            ops::i32_store(vm, 0, l194, 8u32, l192)?;
            ops::i32_store(vm, 0, l194, 12u32, l193)?;
            l195 = l194;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l195));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l28, l15, l52, l30, l31, l2, host)?;
    l196 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l196, 0u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l196, 1u32)?;
            l197 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l196, 4u32)?;
            l198 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l196, 8u32)?;
            l199 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l196, 12u32)?;
            l200 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l201 = s_i32_0;
            ops::i32_store8(vm, 0, l201, 0u32, l197)?;
            ops::i32_store(vm, 0, l201, 4u32, l198)?;
            ops::i32_store(vm, 0, l201, 8u32, l199)?;
            ops::i32_store(vm, 0, l201, 12u32, l200)?;
            l202 = l201;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l202));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l52, host)?;
    l203 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l203, 0u32)?;
    vm.deduct_1(host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 19usize, l0, l28, l15, l30, l2, host)?;
            l204 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l204, 0u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l205 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l206 = s_i32_0;
                    ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                    ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                    l207 = l206;
                    s_i32_0 = ops::i32_load(vm, 0, l204, 8u32)?;
                    l208 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l204, 12u32)?;
                    l209 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l210 = s_i32_0;
                    ops::i32_store8(vm, 0, l210, 0u32, l205)?;
                    ops::i32_store(vm, 0, l210, 4u32, l207)?;
                    ops::i32_store(vm, 0, l210, 8u32, l208)?;
                    ops::i32_store(vm, 0, l210, 12u32, l209)?;
                    l211 = l210;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l211));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l204, 4u32)?;
            l212 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l213 = s_i32_0;
            ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
            ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l214 = s_i32_1;
            ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
            ops::i32_store(vm, 0, l214, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l214, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l214, 16u32, 8101729960644931157i64)?;
            ops::i64_store(vm, 0, l214, 24u32, 2819379189753410149i64)?;
            l215 = l214;
            l216 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l217 = s_i32_1;
            ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
            ops::i32_store(vm, 0, l217, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l217, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l217, 16u32, 39i32)?;
            l218 = l217;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l219 = s_i32_1;
            ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
            ops::i32_store(vm, 0, l219, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l219, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l219, 16u32, l215)?;
            ops::i32_store(vm, 0, l219, 20u32, l216)?;
            ops::i32_store(vm, 0, l219, 24u32, l218)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l213, l219, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l212, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 20usize, s_i32_0, l30, l31, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l220 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l220, 4u32)?;
            'blk_25: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l221 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l222 = s_i32_0;
                    ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                    ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                    l223 = l222;
                    s_i32_0 = ops::i32_load(vm, 0, l204, 8u32)?;
                    l224 = s_i32_0;
                    l225 = l220;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l226 = s_i32_0;
                    ops::i32_store8(vm, 0, l226, 0u32, l221)?;
                    ops::i32_store(vm, 0, l226, 4u32, l223)?;
                    ops::i32_store(vm, 0, l226, 8u32, l224)?;
                    ops::i32_store(vm, 0, l226, 12u32, l225)?;
                    l227 = l226;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l227));
                } else {
                }
            }
            l228 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l203, 4u32)?;
            l229 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l230 = s_i32_0;
            ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
            ops::i32_store(vm, 0, l230, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l230, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l230, 16u32, l229)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l212, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l230, s_i32_1, host)?;
            l231 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l204, 8u32)?;
            l232 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l233 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
            ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
            l234 = l233;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l235 = s_i32_0;
            ops::i32_store8(vm, 0, l235, 0u32, l228)?;
            ops::i32_store(vm, 0, l235, 4u32, l231)?;
            ops::i32_store(vm, 0, l235, 8u32, l232)?;
            ops::i32_store(vm, 0, l235, 12u32, l234)?;
            l236 = l235;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l236));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l52, host)?;
    l237 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l237, 0u32)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 19usize, l0, l28, l15, l30, l2, host)?;
            l238 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l238, 0u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l239 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l240 = s_i32_0;
                    ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                    ops::i32_store(vm, 0, l240, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l240, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                    l241 = l240;
                    s_i32_0 = ops::i32_load(vm, 0, l238, 8u32)?;
                    l242 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l238, 12u32)?;
                    l243 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store8(vm, 0, l244, 0u32, l239)?;
                    ops::i32_store(vm, 0, l244, 4u32, l241)?;
                    ops::i32_store(vm, 0, l244, 8u32, l242)?;
                    ops::i32_store(vm, 0, l244, 12u32, l243)?;
                    l245 = l244;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l245));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l238, 4u32)?;
            l246 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l247 = s_i32_0;
            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
            ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l248 = s_i32_1;
            ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
            ops::i32_store(vm, 0, l248, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l248, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l248, 16u32, 8007533669632600386i64)?;
            ops::i64_store(vm, 0, l248, 24u32, 2338053702200485232i64)?;
            ops::i32_store8(vm, 0, l248, 32u32, 39i32)?;
            l249 = l248;
            l250 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l251 = s_i32_1;
            ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
            ops::i32_store(vm, 0, l251, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l251, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l251, 16u32, 39i32)?;
            l252 = l251;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l253 = s_i32_1;
            ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
            ops::i32_store(vm, 0, l253, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l253, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l253, 16u32, l249)?;
            ops::i32_store(vm, 0, l253, 20u32, l250)?;
            ops::i32_store(vm, 0, l253, 24u32, l252)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l247, l253, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l246, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 20usize, s_i32_0, l30, l31, 2i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l254 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l254, 4u32)?;
            'blk_28: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l255 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l256 = s_i32_0;
                    ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
                    ops::i32_store(vm, 0, l256, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l256, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
                    l257 = l256;
                    s_i32_0 = ops::i32_load(vm, 0, l238, 8u32)?;
                    l258 = s_i32_0;
                    l259 = l254;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l260 = s_i32_0;
                    ops::i32_store8(vm, 0, l260, 0u32, l255)?;
                    ops::i32_store(vm, 0, l260, 4u32, l257)?;
                    ops::i32_store(vm, 0, l260, 8u32, l258)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l260, 12u32, l259)?;
                    l261 = l260;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l261));
                } else {
                }
            }
            l262 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l237, 4u32)?;
            l263 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l264 = s_i32_0;
            ops::i32_store(vm, 0, l264, 0u32, ops::i32_add(l264, 16i32))?;
            ops::i32_store(vm, 0, l264, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l264, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l264, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l264, 16u32, l263)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l246, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l264, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l246, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, s_i32_1, host)?;
            l265 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l238, 8u32)?;
            l266 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l267 = s_i32_0;
            ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
            ops::i32_store(vm, 0, l267, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l267, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
            l268 = l267;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l269 = s_i32_0;
            ops::i32_store8(vm, 0, l269, 0u32, l262)?;
            ops::i32_store(vm, 0, l269, 4u32, l265)?;
            ops::i32_store(vm, 0, l269, 8u32, l266)?;
            ops::i32_store(vm, 0, l269, 12u32, l268)?;
            l270 = l269;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l270));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l52, host)?;
    l271 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l271, 0u32)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 19usize, l0, l28, l15, l30, l2, host)?;
            l272 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l272, 0u32)?;
            'blk_30: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l273 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l274 = s_i32_0;
                    ops::i32_store(vm, 0, l274, 0u32, ops::i32_add(l274, 16i32))?;
                    ops::i32_store(vm, 0, l274, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l274, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l274, 12u32, 1i32)?;
                    l275 = l274;
                    s_i32_0 = ops::i32_load(vm, 0, l272, 8u32)?;
                    l276 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l272, 12u32)?;
                    l277 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l278 = s_i32_0;
                    ops::i32_store8(vm, 0, l278, 0u32, l273)?;
                    ops::i32_store(vm, 0, l278, 4u32, l275)?;
                    ops::i32_store(vm, 0, l278, 8u32, l276)?;
                    ops::i32_store(vm, 0, l278, 12u32, l277)?;
                    l279 = l278;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l279));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l272, 4u32)?;
            l280 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l281 = s_i32_0;
            ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
            ops::i32_store(vm, 0, l281, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l281, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
            l282 = s_i32_1;
            ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
            ops::i32_store(vm, 0, l282, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l282, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l282, 16u32, 2340027244186068308i64)?;
            ops::i64_store(vm, 0, l282, 24u32, 8245937404618567791i64)?;
            ops::i32_store8(vm, 0, l282, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l282, 33u32, 39i32)?;
            l283 = l282;
            l284 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l285 = s_i32_1;
            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
            ops::i32_store(vm, 0, l285, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l285, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l285, 16u32, 39i32)?;
            l286 = l285;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l287 = s_i32_1;
            ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
            ops::i32_store(vm, 0, l287, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l287, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l287, 16u32, l283)?;
            ops::i32_store(vm, 0, l287, 20u32, l284)?;
            ops::i32_store(vm, 0, l287, 24u32, l286)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l281, l287, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l280, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 20usize, s_i32_0, l30, l31, 3i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l288 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l288, 4u32)?;
            'blk_31: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l289 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l290 = s_i32_0;
                    ops::i32_store(vm, 0, l290, 0u32, ops::i32_add(l290, 16i32))?;
                    ops::i32_store(vm, 0, l290, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l290, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l290, 12u32, 1i32)?;
                    l291 = l290;
                    s_i32_0 = ops::i32_load(vm, 0, l272, 8u32)?;
                    l292 = s_i32_0;
                    l293 = l288;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l294 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l294, 0u32, l289)?;
                    ops::i32_store(vm, 0, l294, 4u32, l291)?;
                    ops::i32_store(vm, 0, l294, 8u32, l292)?;
                    ops::i32_store(vm, 0, l294, 12u32, l293)?;
                    l295 = l294;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l295));
                } else {
                }
            }
            l296 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l271, 4u32)?;
            l297 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l298 = s_i32_0;
            ops::i32_store(vm, 0, l298, 0u32, ops::i32_add(l298, 16i32))?;
            ops::i32_store(vm, 0, l298, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l298, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l298, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l298, 16u32, l297)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l280, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l298, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l280, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l280, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, s_i32_1, host)?;
            l299 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l272, 8u32)?;
            l300 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l301 = s_i32_0;
            ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
            ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
            l302 = l301;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l303 = s_i32_0;
            ops::i32_store8(vm, 0, l303, 0u32, l296)?;
            ops::i32_store(vm, 0, l303, 4u32, l299)?;
            ops::i32_store(vm, 0, l303, 8u32, l300)?;
            ops::i32_store(vm, 0, l303, 12u32, l302)?;
            l304 = l303;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l304));
        } else {
        }
    }
    l305 = l0;
    l306 = l28;
    l307 = l15;
    l308 = l52;
    l309 = l30;
    l310 = l31;
    l311 = l2;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    let __t18 = l305;
    let __t19 = l306;
    let __t20 = l307;
    let __t21 = l308;
    let __t22 = l309;
    let __t23 = l310;
    let __t24 = l311;
    return dispatch.tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(c_map, 24usize, __t18, __t19, __t20, __t21, __t22, __t23, __t24);
    }

    #[inline(never)]
    pub fn f_1345aab0541b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1345aab0541b_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_23ef91c74b44(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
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
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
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
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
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
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l6, 24u32)?;
    l7 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, 1i64, host)?;
    l8 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
                    s_i32_0 = ops::i64_eq(s_i64_0, l7);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            l9 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
                        }
                    }
                }
            }
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                    l10 = s_i32_0;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    l14 = l1;
                    l15 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l16 = s_i32_0;
                    vm.memory_copy(0, 0, l16, l14, 28i32, host)?;
                    ops::i64_store(vm, 0, l16, 0u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 7954882443253671013i64)?;
                    ops::i64_store(vm, 0, l19, 32u32, 8315179998406142240i64)?;
                    ops::i64_store(vm, 0, l19, 40u32, 7810757299309389684i64)?;
                    ops::i32_store8(vm, 0, l19, 48u32, 32i32)?;
                    ops::i32_store8(vm, 0, l19, 49u32, 97i32)?;
                    ops::i32_store8(vm, 0, l19, 50u32, 116i32)?;
                    ops::i32_store8(vm, 0, l19, 51u32, 32i32)?;
                    l20 = l19;
                    s_i64_1 = ops::i64_load(vm, 0, l10, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l10, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l21 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l22, 16u32, l20)?;
                    ops::i32_store(vm, 0, l22, 20u32, l21)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l22, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l11)?;
                    ops::i32_store(vm, 0, l24, 4u32, l13)?;
                    ops::i32_store(vm, 0, l24, 8u32, l17)?;
                    ops::i32_store(vm, 0, l24, 12u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l25);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, 1i64, host)?;
            l8 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l27 = l1;
    l28 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l29 = s_i32_0;
    vm.memory_copy(0, 0, l29, l27, 28i32, host)?;
    ops::i64_store(vm, 0, l29, 0u32, l28)?;
    l26 = l29;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l30 = s_i32_0;
    l31 = 0i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, 4i64, host)?;
    l32 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_7;
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l2, 0i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l34 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    l37 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
                    l38 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l39 = s_i32_0;
                    vm.memory_copy(0, 0, l39, l37, 28i32, host)?;
                    ops::i64_store(vm, 0, l39, 0u32, l38)?;
                    l40 = l39;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 24u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l34)?;
                    ops::i32_store(vm, 0, l42, 4u32, l36)?;
                    ops::i32_store(vm, 0, l42, 8u32, l40)?;
                    ops::i32_store(vm, 0, l42, 12u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l43);
                } else {
                }
            }
            l44 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
            l45 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l46 = s_i32_0;
            vm.memory_copy(0, 0, l46, l44, 28i32, host)?;
            ops::i64_store(vm, 0, l46, 0u32, l45)?;
            l26 = l46;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_10: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_7;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l47 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l47, 32u32)?;
            'blk_11: {
                if ops::i64_le_u(s_i64_0, l2) != 0 {
                    break 'blk_7;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l47, 32u32)?;
            'blk_12: {
                if ops::i64_ne(s_i64_0, l32) != 0 {
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    l51 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 8386111998636879465i64)?;
                    ops::i32_store8(vm, 0, l53, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l53, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l53, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l53, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l53, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l53, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l53, 38u32, 32i32)?;
                    l54 = l53;
                    s_i64_1 = ops::i64_load(vm, 0, l47, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l47, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l55 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 54i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l56, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l56, 24u32, 7070694796077397031i64)?;
                    ops::i64_store(vm, 0, l56, 32u32, 8675384376904871788i64)?;
                    ops::i64_store(vm, 0, l56, 40u32, 7142819395916752240i64)?;
                    ops::i32_store8(vm, 0, l56, 48u32, 111i32)?;
                    ops::i32_store8(vm, 0, l56, 49u32, 108i32)?;
                    ops::i32_store8(vm, 0, l56, 50u32, 117i32)?;
                    ops::i32_store8(vm, 0, l56, 51u32, 109i32)?;
                    ops::i32_store8(vm, 0, l56, 52u32, 110i32)?;
                    ops::i32_store8(vm, 0, l56, 53u32, 32i32)?;
                    l57 = l56;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l32, host)?;
                    l58 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 31i32, host)?;
                    l59 = s_i32_1;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l59, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l59, 24u32, 99i32)?;
                    ops::i32_store8(vm, 0, l59, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l59, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l59, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l59, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l59, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l59, 30u32, 32i32)?;
                    l60 = l59;
                    s_i64_1 = ops::i64_load(vm, 0, l47, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_1, host)?;
                    l61 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l62 = s_i32_1;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l62, 16u32, 41i32)?;
                    l63 = l62;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 7i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l64, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l64, 16u32, l54)?;
                    ops::i32_store(vm, 0, l64, 20u32, l55)?;
                    ops::i32_store(vm, 0, l64, 24u32, l57)?;
                    ops::i32_store(vm, 0, l64, 28u32, l58)?;
                    ops::i32_store(vm, 0, l64, 32u32, l60)?;
                    ops::i32_store(vm, 0, l64, 36u32, l61)?;
                    ops::i32_store(vm, 0, l64, 40u32, l63)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l52, l64, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l48)?;
                    ops::i32_store(vm, 0, l66, 4u32, l50)?;
                    ops::i32_store(vm, 0, l66, 8u32, l51)?;
                    ops::i32_store(vm, 0, l66, 12u32, l65)?;
                    l67 = l66;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l67);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 18i32, host)?;
                    l68 = s_i32_1;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l68, 16u32, 105i32)?;
                    ops::i32_store8(vm, 0, l68, 17u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l68, host)?;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    l72 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 43i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l74, 24u32, 7310503448857356064i64)?;
                    ops::i64_store(vm, 0, l74, 32u32, 2334398843973563507i64)?;
                    ops::i32_store8(vm, 0, l74, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l74, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 42u32, 32i32)?;
                    l75 = l74;
                    s_i64_1 = ops::i64_load(vm, 0, l47, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l47, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l76 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l77 = s_i32_1;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l77, 16u32, l75)?;
                    ops::i32_store(vm, 0, l77, 20u32, l76)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l77, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l69)?;
                    ops::i32_store(vm, 0, l79, 4u32, l71)?;
                    ops::i32_store(vm, 0, l79, 8u32, l72)?;
                    ops::i32_store(vm, 0, l79, 12u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l80);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l47, 32u32)?;
            l81 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l47, 24u32)?;
            l82 = s_i64_0;
            l83 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
            l84 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l85 = s_i32_0;
            vm.memory_copy(0, 0, l85, l83, 28i32, host)?;
            ops::i64_store(vm, 0, l85, 0u32, l84)?;
            l26 = l85;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l86 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l86, 32u32)?;
                    'blk_17: {
                        if ops::i64_le_u(s_i64_0, l2) != 0 {
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l86, 24u32)?;
                    'blk_18: {
                        if ops::i64_ne(s_i64_0, l82) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l86, 32u32)?;
                            s_i32_0 = ops::i64_le_u(s_i64_0, l81);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_19: {
                        if s_i32_0 != 0 {
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, 0i64, 0i32, host)?;
                            l87 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 0u32)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l88 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    l91 = l26;
                                    s_i64_0 = ops::i64_load(vm, 0, l87, 16u32)?;
                                    l92 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                    l93 = s_i32_0;
                                    vm.memory_copy(0, 0, l93, l91, 28i32, host)?;
                                    ops::i64_store(vm, 0, l93, 0u32, l92)?;
                                    l94 = l93;
                                    s_i32_0 = ops::i32_load(vm, 0, l87, 24u32)?;
                                    l95 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store8(vm, 0, l96, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l96, 4u32, l90)?;
                                    ops::i32_store(vm, 0, l96, 8u32, l94)?;
                                    ops::i32_store(vm, 0, l96, 12u32, l95)?;
                                    l97 = l96;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l97);
                                } else {
                                }
                            }
                            l98 = l26;
                            s_i64_0 = ops::i64_load(vm, 0, l87, 16u32)?;
                            l99 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l100 = s_i32_0;
                            vm.memory_copy(0, 0, l100, l98, 28i32, host)?;
                            ops::i64_store(vm, 0, l100, 0u32, l99)?;
                            l26 = l100;
                            continue 'blk_16;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l101 = l26;
                            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                            l102 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l103 = s_i32_0;
                            vm.memory_copy(0, 0, l103, l101, 28i32, host)?;
                            ops::i64_store(vm, 0, l103, 0u32, l102)?;
                            l26 = l103;
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l26, 0i32, host)?;
                    l104 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l105 = l104;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l105);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l104, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l30, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l104, 8u32)?;
                    l26 = s_i32_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, 0i64, 0i32, host)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l107 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    l109 = l108;
                    l110 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l106, 16u32)?;
                    l111 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l112 = s_i32_0;
                    vm.memory_copy(0, 0, l112, l110, 28i32, host)?;
                    ops::i64_store(vm, 0, l112, 0u32, l111)?;
                    l113 = l112;
                    s_i32_0 = ops::i32_load(vm, 0, l106, 24u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store8(vm, 0, l115, 0u32, l107)?;
                    ops::i32_store(vm, 0, l115, 4u32, l109)?;
                    ops::i32_store(vm, 0, l115, 8u32, l113)?;
                    ops::i32_store(vm, 0, l115, 12u32, l114)?;
                    l116 = l115;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l116);
                } else {
                }
            }
            l117 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l106, 16u32)?;
            l118 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l119 = s_i32_0;
            vm.memory_copy(0, 0, l119, l117, 28i32, host)?;
            ops::i64_store(vm, 0, l119, 0u32, l118)?;
            l26 = l119;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_25: {
                if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 32u32)?;
                    'blk_26: {
                        if ops::i64_eq(s_i64_0, l81) != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                                    l120 = s_i32_1;
                                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                                    ops::i32_store(vm, 0, l120, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l120, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l120, 16u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l120, 17u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l120, 18u32, 116i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l120, host)?;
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
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l121 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l121, 24u32)?;
                    l122 = s_i64_0;
                    l123 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                    l124 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l125 = s_i32_0;
                    vm.memory_copy(0, 0, l125, l123, 28i32, host)?;
                    ops::i64_store(vm, 0, l125, 0u32, l124)?;
                    l26 = l125;
                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_29: {
                        if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
                            'blk_30: {
                                if ops::i64_eq(s_i64_0, l122) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 32u32)?;
                                    s_i32_0 = ops::i64_gt_u(s_i64_0, l81);
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l126 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l127 = l26;
                                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                                    l128 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                    l129 = s_i32_0;
                                    vm.memory_copy(0, 0, l129, l127, 28i32, host)?;
                                    ops::i64_store(vm, 0, l129, 0u32, l128)?;
                                    l26 = l129;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                                            l130 = s_i32_1;
                                            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                            ops::i32_store(vm, 0, l130, 4u32, 5i32)?;
                                            ops::i32_store(vm, 0, l130, 8u32, 5i32)?;
                                            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l130, 16u32, 102i32)?;
                                            ops::i32_store8(vm, 0, l130, 17u32, 97i32)?;
                                            ops::i32_store8(vm, 0, l130, 18u32, 117i32)?;
                                            ops::i32_store8(vm, 0, l130, 19u32, 108i32)?;
                                            ops::i32_store8(vm, 0, l130, 20u32, 116i32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l130, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                                            l131 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_35: {
                                                if ops::i64_lt_u(l131, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l131, host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_36: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l131, 1i64, host)?;
                                                    l131 = s_i64_0;
                                                } else {
                                                }
                                            }
                                            l132 = l26;
                                            l133 = l131;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                            l134 = s_i32_0;
                                            vm.memory_copy(0, 0, l134, l132, 28i32, host)?;
                                            ops::i64_store(vm, 0, l134, 0u32, l133)?;
                                            l26 = l134;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l26, 0i32, host)?;
                                            l135 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
                                            'blk_37: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l136 = l135;
                                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                    return Ok(l136);
                                                } else {
                                                }
                                            }
                                            s_i32_1 = ops::i32_load(vm, 0, l135, 4u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l30, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_load(vm, 0, l135, 8u32)?;
                                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                                            l137 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_38: {
                                                if ops::i64_lt_u(l137, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l137, host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l137, 1i64, host)?;
                                                    l137 = s_i64_0;
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l135, 8u32)?;
                                            l138 = s_i32_0;
                                            l139 = l137;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                            l140 = s_i32_0;
                                            vm.memory_copy(0, 0, l140, l138, 28i32, host)?;
                                            ops::i64_store(vm, 0, l140, 0u32, l139)?;
                                            l26 = l140;
                                        }
                                    }
                                }
                            }
                        } else {
                            'blk_40: {
                                if l3 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                                } else {
                                    l141 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l142 = s_i32_0;
                                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                                    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                                    l143 = l142;
                                    l144 = l26;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l145 = s_i32_0;
                                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                                    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                                    l146 = s_i32_1;
                                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                                    ops::i32_store(vm, 0, l146, 4u32, 19i32)?;
                                    ops::i32_store(vm, 0, l146, 8u32, 19i32)?;
                                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l146, 16u32, 2334956331002456397i64)?;
                                    ops::i64_store(vm, 0, l146, 24u32, 7234316346693023845i64)?;
                                    ops::i32_store8(vm, 0, l146, 32u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l146, 33u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l146, 34u32, 117i32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                                    l147 = s_i32_2;
                                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                                    ops::i32_store(vm, 0, l147, 4u32, 19i32)?;
                                    ops::i32_store(vm, 0, l147, 8u32, 19i32)?;
                                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l147, 16u32, 8104338719520419956i64)?;
                                    ops::i64_store(vm, 0, l147, 24u32, 2336927755351057778i64)?;
                                    ops::i32_store8(vm, 0, l147, 32u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l147, 33u32, 102i32)?;
                                    ops::i32_store8(vm, 0, l147, 34u32, 116i32)?;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                    l148 = s_i32_3;
                                    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                                    ops::i32_store(vm, 0, l148, 4u32, 12i32)?;
                                    ops::i32_store(vm, 0, l148, 8u32, 12i32)?;
                                    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l148, 16u32, 2843026385035883109i64)?;
                                    ops::i32_store8(vm, 0, l148, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l148, 25u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l148, 26u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l148, 27u32, 32i32)?;
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l147, l148, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l146, s_i32_2, host)?;
                                    l149 = s_i32_1;
                                    s_i64_1 = ops::i64_load(vm, 0, l121, 24u32)?;
                                    s_i64_2 = ops::i64_load(vm, 0, l121, 32u32)?;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                                    l150 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                                    l151 = s_i32_1;
                                    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                                    ops::i32_store(vm, 0, l151, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l151, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l151, 16u32, l149)?;
                                    ops::i32_store(vm, 0, l151, 20u32, l150)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l145, l151, host)?;
                                    l152 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l153 = s_i32_0;
                                    ops::i32_store8(vm, 0, l153, 0u32, l141)?;
                                    ops::i32_store(vm, 0, l153, 4u32, l143)?;
                                    ops::i32_store(vm, 0, l153, 8u32, l144)?;
                                    ops::i32_store(vm, 0, l153, 12u32, l152)?;
                                    l154 = l153;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l154);
                                }
                            }
                        }
                    }
                } else {
                    'blk_41: {
                        if l3 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                        } else {
                            l155 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l156 = s_i32_0;
                            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                            ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                            l157 = l156;
                            l158 = l26;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l159 = s_i32_0;
                            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                            ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 55i32, host)?;
                            l160 = s_i32_1;
                            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                            ops::i32_store(vm, 0, l160, 4u32, 39i32)?;
                            ops::i32_store(vm, 0, l160, 8u32, 39i32)?;
                            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l160, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l160, 24u32, 6998637202073659168i64)?;
                            ops::i64_store(vm, 0, l160, 32u32, 7955933237038380134i64)?;
                            ops::i64_store(vm, 0, l160, 40u32, 7142837047981776935i64)?;
                            ops::i32_store8(vm, 0, l160, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l160, 49u32, 115i32)?;
                            ops::i32_store8(vm, 0, l160, 50u32, 101i32)?;
                            ops::i32_store8(vm, 0, l160, 51u32, 32i32)?;
                            ops::i32_store8(vm, 0, l160, 52u32, 97i32)?;
                            ops::i32_store8(vm, 0, l160, 53u32, 116i32)?;
                            ops::i32_store8(vm, 0, l160, 54u32, 32i32)?;
                            l161 = l160;
                            s_i64_1 = ops::i64_load(vm, 0, l47, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l47, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                            l162 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                            l163 = s_i32_1;
                            ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                            ops::i32_store(vm, 0, l163, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l163, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l163, 16u32, l161)?;
                            ops::i32_store(vm, 0, l163, 20u32, l162)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l159, l163, host)?;
                            l164 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l165 = s_i32_0;
                            ops::i32_store8(vm, 0, l165, 0u32, l155)?;
                            ops::i32_store(vm, 0, l165, 4u32, l157)?;
                            ops::i32_store(vm, 0, l165, 8u32, l158)?;
                            ops::i32_store(vm, 0, l165, 12u32, l164)?;
                            l166 = l165;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l166);
                        }
                    }
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l31, 1i64, host)?;
            l31 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_42: {
        if ops::i64_eq(l31, 0i64) != 0 {
            l167 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
            ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
            l169 = l168;
            l170 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l171 = s_i32_0;
            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l172 = s_i32_1;
            ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
            ops::i32_store(vm, 0, l172, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l172, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l172, 16u32, 7070694796077397031i64)?;
            ops::i64_store(vm, 0, l172, 24u32, 2338600898380656492i64)?;
            l173 = l172;
            s_i64_1 = ops::i64_load(vm, 0, l6, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l6, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l174 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 57i32, host)?;
            l175 = s_i32_1;
            ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
            ops::i32_store(vm, 0, l175, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l175, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l175, 16u32, 8026294645429726496i64)?;
            ops::i64_store(vm, 0, l175, 24u32, 8386019639727060078i64)?;
            ops::i64_store(vm, 0, l175, 32u32, 8007528176368839712i64)?;
            ops::i64_store(vm, 0, l175, 40u32, 2316941931212465518i64)?;
            ops::i64_store(vm, 0, l175, 48u32, 8314035378146469236i64)?;
            ops::i32_store8(vm, 0, l175, 56u32, 101i32)?;
            l176 = l175;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l177 = s_i32_1;
            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
            ops::i32_store(vm, 0, l177, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l177, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l177, 16u32, l173)?;
            ops::i32_store(vm, 0, l177, 20u32, l174)?;
            ops::i32_store(vm, 0, l177, 24u32, l176)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l171, l177, host)?;
            l178 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l179 = s_i32_0;
            ops::i32_store8(vm, 0, l179, 0u32, l167)?;
            ops::i32_store(vm, 0, l179, 4u32, l169)?;
            ops::i32_store(vm, 0, l179, 8u32, l170)?;
            ops::i32_store(vm, 0, l179, 12u32, l178)?;
            l180 = l179;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l180);
        } else {
        }
    }
    l181 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l30, host)?;
    l182 = s_i32_0;
    l183 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l184 = s_i32_0;
    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
    l185 = l184;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l186 = s_i32_0;
    ops::i32_store8(vm, 0, l186, 0u32, l181)?;
    ops::i32_store(vm, 0, l186, 4u32, l182)?;
    ops::i32_store(vm, 0, l186, 8u32, l183)?;
    ops::i32_store(vm, 0, l186, 12u32, l185)?;
    l187 = l186;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l187);
    }

    #[inline(never)]
    pub fn f_d30eaaf7a13e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l113: i64 = 0i64;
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
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    l9 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 0i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l11 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l6, 4i64, host)?;
    l12 = s_i64_0;
    l13 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l14 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l14, 32u32)?;
            'blk_3: {
                if ops::i64_le_u(s_i64_0, l6) != 0 {
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    l20 = l9;
                    l21 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l22 = s_i32_0;
                    vm.memory_copy(0, 0, l22, l20, 28i32, host)?;
                    ops::i32_store(vm, 0, l22, 12u32, l21)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l25, 16u32, 2334393381065944914i64)?;
                    ops::i32_store8(vm, 0, l25, 24u32, 39i32)?;
                    l26 = l25;
                    l27 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l28 = s_i32_1;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l28, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l28, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l28, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l28, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l28, 20u32, 32i32)?;
                    l29 = l28;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
                    l30 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 34i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l31, 16u32, 2336912048654477344i64)?;
                    ops::i64_store(vm, 0, l31, 24u32, 8026013191944301925i64)?;
                    ops::i32_store8(vm, 0, l31, 32u32, 100i32)?;
                    ops::i32_store8(vm, 0, l31, 33u32, 121i32)?;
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
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, l33, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store8(vm, 0, l35, 0u32, l15)?;
                    ops::i32_store(vm, 0, l35, 4u32, l17)?;
                    ops::i32_store(vm, 0, l35, 8u32, l19)?;
                    ops::i32_store(vm, 0, l35, 12u32, l23)?;
                    ops::i32_store(vm, 0, l35, 16u32, l34)?;
                    l36 = l35;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l36);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l6, 0i32, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l38 = 0i32;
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
                            l43 = l9;
                            s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
                            l44 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l45 = s_i32_0;
                            vm.memory_copy(0, 0, l45, l43, 28i32, host)?;
                            ops::i64_store(vm, 0, l45, 0u32, l44)?;
                            l46 = l45;
                            l47 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l48 = s_i32_0;
                            vm.memory_copy(0, 0, l48, l46, 28i32, host)?;
                            ops::i32_store(vm, 0, l48, 12u32, l47)?;
                            l49 = l48;
                            s_i32_0 = ops::i32_load(vm, 0, l37, 24u32)?;
                            l50 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l38)?;
                            ops::i32_store(vm, 0, l51, 4u32, l40)?;
                            ops::i32_store(vm, 0, l51, 8u32, l42)?;
                            ops::i32_store(vm, 0, l51, 12u32, l49)?;
                            ops::i32_store(vm, 0, l51, 16u32, l50)?;
                            l52 = l51;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                    l53 = l9;
                    s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
                    l54 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l55 = s_i32_0;
                    vm.memory_copy(0, 0, l55, l53, 28i32, host)?;
                    ops::i64_store(vm, 0, l55, 0u32, l54)?;
                    l9 = l55;
                    continue 'blk_2;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l14, 32u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, l12) != 0 {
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
                    l61 = l9;
                    l62 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l63 = s_i32_0;
                    vm.memory_copy(0, 0, l63, l61, 28i32, host)?;
                    ops::i32_store(vm, 0, l63, 12u32, l62)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 8386111998636879465i64)?;
                    ops::i32_store8(vm, 0, l66, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l66, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l66, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l66, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l66, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l66, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l66, 38u32, 32i32)?;
                    l67 = l66;
                    s_i64_1 = ops::i64_load(vm, 0, l14, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l14, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l68 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 33i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l69, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l69, 24u32, 2334393381065944946i64)?;
                    ops::i32_store8(vm, 0, l69, 32u32, 39i32)?;
                    l70 = l69;
                    l71 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l72 = s_i32_1;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7162254444798156839i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 8461260271458215284i64)?;
                    ops::i32_store8(vm, 0, l72, 32u32, 109i32)?;
                    ops::i32_store8(vm, 0, l72, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l72, 34u32, 32i32)?;
                    l73 = l72;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l12, host)?;
                    l74 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 31i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l75, 24u32, 99i32)?;
                    ops::i32_store8(vm, 0, l75, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l75, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l75, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l75, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l75, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l75, 30u32, 32i32)?;
                    l76 = l75;
                    s_i64_1 = ops::i64_load(vm, 0, l14, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                    l77 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l78 = s_i32_1;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l78, 16u32, 41i32)?;
                    l79 = l78;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
                    l80 = s_i32_1;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l80, 16u32, l67)?;
                    ops::i32_store(vm, 0, l80, 20u32, l68)?;
                    ops::i32_store(vm, 0, l80, 24u32, l70)?;
                    ops::i32_store(vm, 0, l80, 28u32, l71)?;
                    ops::i32_store(vm, 0, l80, 32u32, l73)?;
                    ops::i32_store(vm, 0, l80, 36u32, l74)?;
                    ops::i32_store(vm, 0, l80, 40u32, l76)?;
                    ops::i32_store(vm, 0, l80, 44u32, l77)?;
                    ops::i32_store(vm, 0, l80, 48u32, l79)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l65, l80, host)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l56)?;
                    ops::i32_store(vm, 0, l82, 4u32, l58)?;
                    ops::i32_store(vm, 0, l82, 8u32, l60)?;
                    ops::i32_store(vm, 0, l82, 12u32, l64)?;
                    ops::i32_store(vm, 0, l82, 16u32, l81)?;
                    l83 = l82;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l83);
                } else {
                }
            }
            l13 = 1i32;
            break 'blk_1;
            break 'blk_2;
        }
    }
    'blk_7: {
        if ops::i32_eqz(l13) != 0 {
            l84 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l88 = l87;
            l89 = l9;
            l90 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l91 = s_i32_0;
            vm.memory_copy(0, 0, l91, l89, 28i32, host)?;
            ops::i32_store(vm, 0, l91, 12u32, l90)?;
            l92 = l91;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l94, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l94, 24u32, 39i32)?;
            l95 = l94;
            l96 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
            l97 = s_i32_1;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l97, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l97, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l97, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l97, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l97, 20u32, 32i32)?;
            l98 = l97;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
            l99 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 41i32, host)?;
            l100 = s_i32_1;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l100, 16u32, 7234303152485659168i64)?;
            ops::i64_store(vm, 0, l100, 24u32, 8388366761456518432i64)?;
            ops::i64_store(vm, 0, l100, 32u32, 7237111017740005224i64)?;
            ops::i32_store8(vm, 0, l100, 40u32, 121i32)?;
            l101 = l100;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
            l102 = s_i32_1;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l102, 16u32, l95)?;
            ops::i32_store(vm, 0, l102, 20u32, l96)?;
            ops::i32_store(vm, 0, l102, 24u32, l98)?;
            ops::i32_store(vm, 0, l102, 28u32, l99)?;
            ops::i32_store(vm, 0, l102, 32u32, l101)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l93, l102, host)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l84)?;
            ops::i32_store(vm, 0, l104, 4u32, l86)?;
            ops::i32_store(vm, 0, l104, 8u32, l88)?;
            ops::i32_store(vm, 0, l104, 12u32, l92)?;
            ops::i32_store(vm, 0, l104, 16u32, l103)?;
            l105 = l104;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l105);
        } else {
        }
    }
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_8;
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l6, 0i32, host)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l107 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    l112 = l9;
                    s_i64_0 = ops::i64_load(vm, 0, l106, 16u32)?;
                    l113 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l114 = s_i32_0;
                    vm.memory_copy(0, 0, l114, l112, 28i32, host)?;
                    ops::i64_store(vm, 0, l114, 0u32, l113)?;
                    l115 = l114;
                    l116 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l117 = s_i32_0;
                    vm.memory_copy(0, 0, l117, l115, 28i32, host)?;
                    ops::i32_store(vm, 0, l117, 12u32, l116)?;
                    l118 = l117;
                    s_i32_0 = ops::i32_load(vm, 0, l106, 24u32)?;
                    l119 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store8(vm, 0, l120, 0u32, l107)?;
                    ops::i32_store(vm, 0, l120, 4u32, l109)?;
                    ops::i32_store(vm, 0, l120, 8u32, l111)?;
                    ops::i32_store(vm, 0, l120, 12u32, l118)?;
                    ops::i32_store(vm, 0, l120, 16u32, l119)?;
                    l121 = l120;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l121);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l106, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
            l122 = l9;
            s_i64_0 = ops::i64_load(vm, 0, l106, 16u32)?;
            l123 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l124 = s_i32_0;
            vm.memory_copy(0, 0, l124, l122, 28i32, host)?;
            ops::i64_store(vm, 0, l124, 0u32, l123)?;
            l9 = l124;
            s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_11: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_8;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l125 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l125, 32u32)?;
            'blk_12: {
                if ops::i64_le_u(s_i64_0, l6) != 0 {
                    break 'blk_8;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l125, 32u32)?;
            'blk_13: {
                if ops::i64_eq(s_i64_0, l12) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l126 = s_i32_1;
                            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                            ops::i32_store(vm, 0, l126, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l126, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l126, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l126, 17u32, 101i32)?;
                            ops::i32_store8(vm, 0, l126, 18u32, 115i32)?;
                            ops::i32_store8(vm, 0, l126, 19u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l126, host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l9, l12, l7, host)?;
                    l127 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l127, 0u32)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l128 = 0i32;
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
                            s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                            l133 = s_i32_0;
                            l134 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l135 = s_i32_0;
                            vm.memory_copy(0, 0, l135, l133, 28i32, host)?;
                            ops::i32_store(vm, 0, l135, 12u32, l134)?;
                            l136 = l135;
                            s_i32_0 = ops::i32_load(vm, 0, l127, 12u32)?;
                            l137 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store8(vm, 0, l138, 0u32, l128)?;
                            ops::i32_store(vm, 0, l138, 4u32, l130)?;
                            ops::i32_store(vm, 0, l138, 8u32, l132)?;
                            ops::i32_store(vm, 0, l138, 12u32, l136)?;
                            ops::i32_store(vm, 0, l138, 16u32, l137)?;
                            l139 = l138;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l139);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l127, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l10, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                    l9 = s_i32_0;
                } else {
                    break 'blk_8;
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
    s_i32_4 = ops::i32_load8_u(vm, 0, l9, 25u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l140 = s_i32_5;
    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
    l141 = s_i32_6;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l141, 16u32, 2334393381065944946i64)?;
    ops::i32_store8(vm, 0, l141, 24u32, 39i32)?;
    l142 = l141;
    l143 = l3;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
    l144 = s_i32_6;
    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
    ops::i32_store(vm, 0, l144, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l144, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l144, 16u32, 39i32)?;
    l145 = l144;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l146 = s_i32_6;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
    ops::i32_store(vm, 0, l146, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l146, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l146, 16u32, l142)?;
    ops::i32_store(vm, 0, l146, 20u32, l143)?;
    ops::i32_store(vm, 0, l146, 24u32, l145)?;
    s_i32_5 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l140, l146, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 13usize, l0, s_i64_1, l6, l12, s_i32_4, s_i32_5, host)?;
    l147 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l148 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l149 = s_i32_0;
            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
            l150 = l149;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l151 = s_i32_0;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            l152 = l151;
            l153 = l9;
            l154 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l155 = s_i32_0;
            vm.memory_copy(0, 0, l155, l153, 28i32, host)?;
            ops::i32_store(vm, 0, l155, 12u32, l154)?;
            l156 = l155;
            s_i32_0 = ops::i32_load(vm, 0, l147, 8u32)?;
            l157 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l158 = s_i32_0;
            ops::i32_store8(vm, 0, l158, 0u32, l148)?;
            ops::i32_store(vm, 0, l158, 4u32, l150)?;
            ops::i32_store(vm, 0, l158, 8u32, l152)?;
            ops::i32_store(vm, 0, l158, 12u32, l156)?;
            ops::i32_store(vm, 0, l158, 16u32, l157)?;
            l159 = l158;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l159);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l160 = s_i32_0;
    l161 = l9;
    s_i32_1 = ops::i32_load(vm, 0, l147, 4u32)?;
    l162 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l163 = s_i32_1;
    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
    ops::i32_store(vm, 0, l163, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l163, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l163, 16u32, l162)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l160, l163, host)?;
    l164 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l165 = s_i32_0;
    vm.memory_copy(0, 0, l165, l161, 28i32, host)?;
    ops::i32_store(vm, 0, l165, 8u32, l164)?;
    l9 = l165;
    l166 = 0i64;
    'blk_18: {
        'blk_19: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_18;
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l6, 0i32, host)?;
            l167 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 0u32)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l168 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    l170 = l169;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                    l172 = l171;
                    l173 = l9;
                    s_i64_0 = ops::i64_load(vm, 0, l167, 16u32)?;
                    l174 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l175 = s_i32_0;
                    vm.memory_copy(0, 0, l175, l173, 28i32, host)?;
                    ops::i64_store(vm, 0, l175, 0u32, l174)?;
                    l176 = l175;
                    l177 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l178 = s_i32_0;
                    vm.memory_copy(0, 0, l178, l176, 28i32, host)?;
                    ops::i32_store(vm, 0, l178, 8u32, l177)?;
                    l179 = l178;
                    l180 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l181 = s_i32_0;
                    vm.memory_copy(0, 0, l181, l179, 28i32, host)?;
                    ops::i32_store(vm, 0, l181, 12u32, l180)?;
                    l182 = l181;
                    s_i32_0 = ops::i32_load(vm, 0, l167, 24u32)?;
                    l183 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l184 = s_i32_0;
                    ops::i32_store8(vm, 0, l184, 0u32, l168)?;
                    ops::i32_store(vm, 0, l184, 4u32, l170)?;
                    ops::i32_store(vm, 0, l184, 8u32, l172)?;
                    ops::i32_store(vm, 0, l184, 12u32, l182)?;
                    ops::i32_store(vm, 0, l184, 16u32, l183)?;
                    l185 = l184;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l185);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l167, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
            l186 = l9;
            s_i64_0 = ops::i64_load(vm, 0, l167, 16u32)?;
            l187 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l188 = s_i32_0;
            vm.memory_copy(0, 0, l188, l186, 28i32, host)?;
            ops::i64_store(vm, 0, l188, 0u32, l187)?;
            l9 = l188;
            s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_21: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_18;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l189 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l189, 32u32)?;
            'blk_22: {
                if ops::i64_le_u(s_i64_0, l6) != 0 {
                    break 'blk_18;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l189, 32u32)?;
            'blk_23: {
                if ops::i64_ne(s_i64_0, l12) != 0 {
                    l190 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l191 = s_i32_0;
                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                    l192 = l191;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l193 = s_i32_0;
                    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                    ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                    l194 = l193;
                    l195 = l9;
                    l196 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l197 = s_i32_0;
                    vm.memory_copy(0, 0, l197, l195, 28i32, host)?;
                    ops::i32_store(vm, 0, l197, 8u32, l196)?;
                    l198 = l197;
                    l199 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l200 = s_i32_0;
                    vm.memory_copy(0, 0, l200, l198, 28i32, host)?;
                    ops::i32_store(vm, 0, l200, 12u32, l199)?;
                    l201 = l200;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l202 = s_i32_0;
                    ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                    ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 42i32, host)?;
                    l203 = s_i32_1;
                    ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                    ops::i32_store(vm, 0, l203, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l203, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l203, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l203, 24u32, 7954874742192759909i64)?;
                    ops::i64_store(vm, 0, l203, 32u32, 6998715245723410804i64)?;
                    ops::i32_store8(vm, 0, l203, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l203, 41u32, 32i32)?;
                    l204 = l203;
                    s_i64_1 = ops::i64_load(vm, 0, l189, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l189, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l205 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 33i32, host)?;
                    l206 = s_i32_1;
                    ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                    ops::i32_store(vm, 0, l206, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l206, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l206, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l206, 24u32, 2334393381065944946i64)?;
                    ops::i32_store8(vm, 0, l206, 32u32, 39i32)?;
                    l207 = l206;
                    l208 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l209 = s_i32_1;
                    ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
                    ops::i32_store(vm, 0, l209, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l209, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l209, 16u32, 7162254444798156839i64)?;
                    ops::i64_store(vm, 0, l209, 24u32, 8461260271458215284i64)?;
                    ops::i32_store8(vm, 0, l209, 32u32, 109i32)?;
                    ops::i32_store8(vm, 0, l209, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l209, 34u32, 32i32)?;
                    l210 = l209;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l12, host)?;
                    l211 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l212 = s_i32_1;
                    ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
                    ops::i32_store(vm, 0, l212, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l212, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l212, 16u32, 41i32)?;
                    l213 = l212;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l214 = s_i32_1;
                    ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
                    ops::i32_store(vm, 0, l214, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l214, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l214, 16u32, l204)?;
                    ops::i32_store(vm, 0, l214, 20u32, l205)?;
                    ops::i32_store(vm, 0, l214, 24u32, l207)?;
                    ops::i32_store(vm, 0, l214, 28u32, l208)?;
                    ops::i32_store(vm, 0, l214, 32u32, l210)?;
                    ops::i32_store(vm, 0, l214, 36u32, l211)?;
                    ops::i32_store(vm, 0, l214, 40u32, l213)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l202, l214, host)?;
                    l215 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l216 = s_i32_0;
                    ops::i32_store8(vm, 0, l216, 0u32, l190)?;
                    ops::i32_store(vm, 0, l216, 4u32, l192)?;
                    ops::i32_store(vm, 0, l216, 8u32, l194)?;
                    ops::i32_store(vm, 0, l216, 12u32, l201)?;
                    ops::i32_store(vm, 0, l216, 16u32, l215)?;
                    l217 = l216;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l217);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l218 = s_i32_1;
                    ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
                    ops::i32_store(vm, 0, l218, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l218, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l218, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l218, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l218, 18u32, 115i32)?;
                    ops::i32_store8(vm, 0, l218, 19u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l218, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l219 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l220 = s_i32_0;
                    ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
                    ops::i32_store(vm, 0, l220, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l220, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
                    l221 = l220;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l222 = s_i32_0;
                    ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                    ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                    l223 = l222;
                    l224 = l9;
                    l225 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l226 = s_i32_0;
                    vm.memory_copy(0, 0, l226, l224, 28i32, host)?;
                    ops::i32_store(vm, 0, l226, 8u32, l225)?;
                    l227 = l226;
                    l228 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l229 = s_i32_0;
                    vm.memory_copy(0, 0, l229, l227, 28i32, host)?;
                    ops::i32_store(vm, 0, l229, 12u32, l228)?;
                    l230 = l229;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l231 = s_i32_0;
                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l232 = s_i32_1;
                    ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
                    ops::i32_store(vm, 0, l232, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l232, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l232, 16u32, 7070694796077397031i64)?;
                    ops::i64_store(vm, 0, l232, 24u32, 2338600898380656492i64)?;
                    l233 = l232;
                    s_i64_1 = ops::i64_load(vm, 0, l189, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l189, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l234 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l235 = s_i32_1;
                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                    ops::i32_store(vm, 0, l235, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l235, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l235, 16u32, 8097789289514233120i64)?;
                    ops::i64_store(vm, 0, l235, 24u32, 7378411456013886832i64)?;
                    ops::i32_store8(vm, 0, l235, 32u32, 111i32)?;
                    ops::i32_store8(vm, 0, l235, 33u32, 114i32)?;
                    ops::i32_store8(vm, 0, l235, 34u32, 101i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l236 = s_i32_2;
                    ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
                    ops::i32_store(vm, 0, l236, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l236, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l236, 16u32, 7308895194176254496i64)?;
                    ops::i64_store(vm, 0, l236, 24u32, 8391086236469518880i64)?;
                    ops::i32_store8(vm, 0, l236, 32u32, 97i32)?;
                    ops::i32_store8(vm, 0, l236, 33u32, 116i32)?;
                    ops::i32_store8(vm, 0, l236, 34u32, 101i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l237 = s_i32_3;
                    ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                    ops::i32_store(vm, 0, l237, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l237, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l237, 16u32, 109i32)?;
                    ops::i32_store8(vm, 0, l237, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l237, 18u32, 110i32)?;
                    ops::i32_store8(vm, 0, l237, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l237, 20u32, 115i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l236, l237, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l235, s_i32_2, host)?;
                    l238 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l239 = s_i32_1;
                    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                    ops::i32_store(vm, 0, l239, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l239, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l239, 16u32, l233)?;
                    ops::i32_store(vm, 0, l239, 20u32, l234)?;
                    ops::i32_store(vm, 0, l239, 24u32, l238)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l231, l239, host)?;
                    l240 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l241 = s_i32_0;
                    ops::i32_store8(vm, 0, l241, 0u32, l219)?;
                    ops::i32_store(vm, 0, l241, 4u32, l221)?;
                    ops::i32_store(vm, 0, l241, 8u32, l223)?;
                    ops::i32_store(vm, 0, l241, 12u32, l230)?;
                    ops::i32_store(vm, 0, l241, 16u32, l240)?;
                    l242 = l241;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l242);
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l166, 1i64, host)?;
            l166 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l0, l9, l7, host)?;
            l243 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l243, 0u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l244 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l245 = s_i32_0;
                    ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
                    ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
                    l246 = l245;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l247 = s_i32_0;
                    ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                    ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                    l248 = l247;
                    s_i32_0 = ops::i32_load(vm, 0, l243, 8u32)?;
                    l249 = s_i32_0;
                    l250 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l251 = s_i32_0;
                    vm.memory_copy(0, 0, l251, l249, 28i32, host)?;
                    ops::i32_store(vm, 0, l251, 8u32, l250)?;
                    l252 = l251;
                    l253 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l254 = s_i32_0;
                    vm.memory_copy(0, 0, l254, l252, 28i32, host)?;
                    ops::i32_store(vm, 0, l254, 12u32, l253)?;
                    l255 = l254;
                    s_i32_0 = ops::i32_load(vm, 0, l243, 12u32)?;
                    l256 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l257 = s_i32_0;
                    ops::i32_store8(vm, 0, l257, 0u32, l244)?;
                    ops::i32_store(vm, 0, l257, 4u32, l246)?;
                    ops::i32_store(vm, 0, l257, 8u32, l248)?;
                    ops::i32_store(vm, 0, l257, 12u32, l255)?;
                    ops::i32_store(vm, 0, l257, 16u32, l256)?;
                    l258 = l257;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l258);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l243, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l243, 8u32)?;
            l9 = s_i32_0;
            continue 'blk_19;
            break 'blk_19;
        }
    }
    l259 = l9;
    l260 = l160;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l261 = s_i32_0;
    vm.memory_copy(0, 0, l261, l259, 28i32, host)?;
    ops::i32_store(vm, 0, l261, 8u32, l260)?;
    l262 = l261;
    l263 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l264 = s_i32_0;
    vm.memory_copy(0, 0, l264, l262, 28i32, host)?;
    ops::i32_store(vm, 0, l264, 12u32, l263)?;
    l9 = l264;
    'blk_27: {
        if ops::i64_eq(l166, 0i64) != 0 {
            l265 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l266 = s_i32_0;
            ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
            ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
            l267 = l266;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l268 = s_i32_0;
            ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
            ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
            l269 = l268;
            l270 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l271 = s_i32_0;
            ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
            ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
            l272 = s_i32_1;
            ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
            ops::i32_store(vm, 0, l272, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l272, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l272, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l272, 24u32, 39i32)?;
            l273 = l272;
            l274 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
            l275 = s_i32_1;
            ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
            ops::i32_store(vm, 0, l275, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l275, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l275, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l275, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l275, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l275, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l275, 20u32, 32i32)?;
            l276 = l275;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
            l277 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
            l278 = s_i32_1;
            ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
            ops::i32_store(vm, 0, l278, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l278, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l278, 16u32, 7018895703782288672i64)?;
            ops::i64_store(vm, 0, l278, 24u32, 7308251979533280630i64)?;
            ops::i32_store8(vm, 0, l278, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l278, 33u32, 115i32)?;
            ops::i32_store8(vm, 0, l278, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l278, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l278, 36u32, 111i32)?;
            ops::i32_store8(vm, 0, l278, 37u32, 110i32)?;
            ops::i32_store8(vm, 0, l278, 38u32, 101i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
            l279 = s_i32_2;
            ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
            ops::i32_store(vm, 0, l279, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l279, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l279, 16u32, 8675375962947281440i64)?;
            ops::i64_store(vm, 0, l279, 24u32, 7957695011165139568i64)?;
            ops::i32_store8(vm, 0, l279, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l279, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l279, 34u32, 114i32)?;
            ops::i32_store8(vm, 0, l279, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l279, 36u32, 115i32)?;
            ops::i32_store8(vm, 0, l279, 37u32, 116i32)?;
            ops::i32_store8(vm, 0, l279, 38u32, 97i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
            l280 = s_i32_3;
            ops::i32_store(vm, 0, l280, 0u32, ops::i32_add(l280, 16i32))?;
            ops::i32_store(vm, 0, l280, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l280, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l280, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l280, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l280, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l280, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l280, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l280, 20u32, 110i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l280, 21u32, 116i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l279, l280, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l278, s_i32_2, host)?;
            l281 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
            l282 = s_i32_1;
            ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
            ops::i32_store(vm, 0, l282, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l282, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l282, 16u32, l273)?;
            ops::i32_store(vm, 0, l282, 20u32, l274)?;
            ops::i32_store(vm, 0, l282, 24u32, l276)?;
            ops::i32_store(vm, 0, l282, 28u32, l277)?;
            ops::i32_store(vm, 0, l282, 32u32, l281)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l271, l282, host)?;
            l283 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l284 = s_i32_0;
            ops::i32_store8(vm, 0, l284, 0u32, l265)?;
            ops::i32_store(vm, 0, l284, 4u32, l267)?;
            ops::i32_store(vm, 0, l284, 8u32, l269)?;
            ops::i32_store(vm, 0, l284, 12u32, l270)?;
            ops::i32_store(vm, 0, l284, 16u32, l283)?;
            l285 = l284;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l285);
        } else {
        }
    }
    l286 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l10, host)?;
    l287 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l288 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l289 = s_i32_0;
    ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
    ops::i32_store(vm, 0, l289, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l289, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l289, 16u32, l288)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l11, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l289, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    l290 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l291 = s_i32_1;
    ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
    ops::i32_store(vm, 0, l291, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l291, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l291, 16u32, l290)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l291, host)?;
    l292 = s_i32_0;
    l293 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l294 = s_i32_0;
    ops::i32_store(vm, 0, l294, 0u32, ops::i32_add(l294, 16i32))?;
    ops::i32_store(vm, 0, l294, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l294, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l294, 12u32, 1i32)?;
    l295 = l294;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l296 = s_i32_0;
    ops::i32_store8(vm, 0, l296, 0u32, l286)?;
    ops::i32_store(vm, 0, l296, 4u32, l287)?;
    ops::i32_store(vm, 0, l296, 8u32, l292)?;
    ops::i32_store(vm, 0, l296, 12u32, l293)?;
    ops::i32_store(vm, 0, l296, 16u32, l295)?;
    l297 = l296;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l297);
    }

    #[inline(never)]
    pub fn f_f5531289b30d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = p6;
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l45: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_2 = ops::i32_load8_u(vm, 0, l1, 25u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, s_i32_2, host)?;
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
            l12 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l8, 32u32)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l14 = s_i32_0;
            vm.memory_copy(0, 0, l14, l12, 28i32, host)?;
            ops::i64_store(vm, 0, l14, 0u32, l13)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l8, 40u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l9)?;
            ops::i32_store(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l20 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l21 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 24u32)?;
    l22 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 32u32)?;
    l23 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l23, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l24 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 8i64, host)?;
    l25 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l26 = s_i32_0;
    l27 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l23, host)?;
            l28 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l28, 24u32)?;
            'blk_4: {
                if ops::i64_ne(s_i64_0, l24) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l28, 32u32)?;
                    'blk_5: {
                        if ops::i64_eq(s_i64_0, l25) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l28, 24u32)?;
                            l24 = s_i64_0;
                        } else {
                            break 'blk_2;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7598827592797417071i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 7306071583668331886i64)?;
            ops::i32_store8(vm, 0, l29, 32u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, l23, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    l34 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l30, 32u32)?;
                    l35 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l36 = s_i32_0;
                    vm.memory_copy(0, 0, l36, l34, 28i32, host)?;
                    ops::i64_store(vm, 0, l36, 0u32, l35)?;
                    l37 = l36;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 40u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l31)?;
                    ops::i32_store(vm, 0, l39, 4u32, l33)?;
                    ops::i32_store(vm, 0, l39, 8u32, l37)?;
                    ops::i32_store(vm, 0, l39, 12u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l40);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l26, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l30, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l26, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l30, 32u32)?;
            l23 = s_i64_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l23, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l24 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l27, 1i64, host)?;
            l27 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l19, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l42 = s_i32_0;
    l44 = l1;
    l45 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l46 = s_i32_0;
    vm.memory_copy(0, 0, l46, l44, 28i32, host)?;
    ops::i64_store(vm, 0, l46, 0u32, l45)?;
    l47 = l46;
    l48 = l27;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l49 = s_i32_1;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l49, 16u32, l48)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l49, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l51 = s_i32_0;
    vm.memory_copy(0, 0, l51, l47, 28i32, host)?;
    ops::i32_store(vm, 0, l51, 12u32, l50)?;
    l43 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    l52 = l53;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l54 = l55;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_9: {
        if ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l23, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l56 = l43;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l23, 1i64, host)?;
            l57 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l58 = s_i32_1;
            vm.memory_copy(0, 0, l58, l56, 28i32, host)?;
            ops::i64_store(vm, 0, l58, 0u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l0, l58, l41, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
            l60 = s_i32_0;
            l61 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l62 = s_i32_0;
            vm.memory_copy(0, 0, l62, l60, 28i32, host)?;
            ops::i32_store(vm, 0, l62, 12u32, l61)?;
            l43 = l62;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    l66 = l43;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 12u32)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store8(vm, 0, l68, 0u32, l63)?;
                    ops::i32_store(vm, 0, l68, 4u32, l65)?;
                    ops::i32_store(vm, 0, l68, 8u32, l66)?;
                    ops::i32_store(vm, 0, l68, 12u32, l67)?;
                    l69 = l68;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l69);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 24u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l43, 0u32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
                    l70 = s_i32_2;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 29i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 29i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 7955925892427179617i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 2845473559662193004i64)?;
                    ops::i64_store(vm, 0, l70, 32u32, 7308895194176254496i64)?;
                    ops::i32_store8(vm, 0, l70, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l70, 41u32, 98i32)?;
                    ops::i32_store8(vm, 0, l70, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l70, 43u32, 100i32)?;
                    ops::i32_store8(vm, 0, l70, 44u32, 121i32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l0, s_i64_1, l70, host)?;
                    l71 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l72 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            l74 = l73;
                            l75 = l43;
                            s_i64_0 = ops::i64_load(vm, 0, l71, 24u32)?;
                            l76 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l77 = s_i32_0;
                            vm.memory_copy(0, 0, l77, l75, 28i32, host)?;
                            ops::i64_store(vm, 0, l77, 0u32, l76)?;
                            l78 = l77;
                            s_i32_0 = ops::i32_load(vm, 0, l71, 32u32)?;
                            l79 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store8(vm, 0, l80, 0u32, l72)?;
                            ops::i32_store(vm, 0, l80, 4u32, l74)?;
                            ops::i32_store(vm, 0, l80, 8u32, l78)?;
                            ops::i32_store(vm, 0, l80, 12u32, l79)?;
                            l81 = l80;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l81);
                        } else {
                        }
                    }
                    l82 = l43;
                    s_i64_0 = ops::i64_load(vm, 0, l71, 24u32)?;
                    l83 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l84 = s_i32_0;
                    vm.memory_copy(0, 0, l84, l82, 28i32, host)?;
                    ops::i64_store(vm, 0, l84, 0u32, l83)?;
                    l43 = l84;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            l54 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l43, l42, l20, l21, l22, l6, l41, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l86 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    l88 = l87;
                    s_i32_0 = ops::i32_load(vm, 0, l85, 12u32)?;
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l85, 16u32)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l86)?;
                    ops::i32_store(vm, 0, l91, 4u32, l88)?;
                    ops::i32_store(vm, 0, l91, 8u32, l89)?;
                    ops::i32_store(vm, 0, l91, 12u32, l90)?;
                    l92 = l91;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l92);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 12u32)?;
            l43 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l26, host)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l93, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1), host)?;
    s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l54, 4u32)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_2), 16i64, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_1), s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
    l94 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l94, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l94, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l3, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, l19, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, l93, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
    'blk_15: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l94, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, l52, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l94, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l94, l54, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l94, s_i32_1, host)?;
    l95 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l94, host)?;
    l96 = s_i32_0;
    l97 = l43;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    l99 = l98;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l100 = s_i32_0;
    ops::i32_store8(vm, 0, l100, 0u32, l95)?;
    ops::i32_store(vm, 0, l100, 4u32, l96)?;
    ops::i32_store(vm, 0, l100, 8u32, l97)?;
    ops::i32_store(vm, 0, l100, 12u32, l99)?;
    l101 = l100;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l101);
    }

    #[inline(never)]
    pub fn f_c6d41a6c0eaa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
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
    let mut l119: i64 = 0i64;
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
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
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
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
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
    let mut l236: i64 = 0i64;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 24u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 32u32)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
    l7 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 55i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l15, 24u32, 7021238698534596128i64)?;
            ops::i64_store(vm, 0, l15, 32u32, 2335244368633423203i64)?;
            ops::i64_store(vm, 0, l15, 40u32, 8441751702229771873i64)?;
            ops::i32_store8(vm, 0, l15, 48u32, 115i32)?;
            ops::i32_store8(vm, 0, l15, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l15, 50u32, 39i32)?;
            ops::i32_store8(vm, 0, l15, 51u32, 32i32)?;
            ops::i32_store8(vm, 0, l15, 52u32, 97i32)?;
            ops::i32_store8(vm, 0, l15, 53u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 54u32, 32i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l8)?;
            ops::i32_store(vm, 0, l20, 4u32, l10)?;
            ops::i32_store(vm, 0, l20, 8u32, l12)?;
            ops::i64_store(vm, 0, l20, 16u32, l13)?;
            ops::i32_store(vm, 0, l20, 24u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            l28 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 55i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l30, 24u32, 7021238698534596128i64)?;
            ops::i64_store(vm, 0, l30, 32u32, 2335244368633423203i64)?;
            ops::i64_store(vm, 0, l30, 40u32, 8441751702229771873i64)?;
            ops::i32_store8(vm, 0, l30, 48u32, 115i32)?;
            ops::i32_store8(vm, 0, l30, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 50u32, 39i32)?;
            ops::i32_store8(vm, 0, l30, 51u32, 32i32)?;
            ops::i32_store8(vm, 0, l30, 52u32, 97i32)?;
            ops::i32_store8(vm, 0, l30, 53u32, 116i32)?;
            ops::i32_store8(vm, 0, l30, 54u32, 32i32)?;
            l31 = l30;
            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l32 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l33, 16u32, l31)?;
            ops::i32_store(vm, 0, l33, 20u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l29, l33, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l23)?;
            ops::i32_store(vm, 0, l35, 4u32, l25)?;
            ops::i32_store(vm, 0, l35, 8u32, l27)?;
            ops::i64_store(vm, 0, l35, 16u32, l28)?;
            ops::i32_store(vm, 0, l35, 24u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l36);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l37 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l38, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l37, l38, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l40 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l43 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            l45 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 59i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 43i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 43i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l47, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l47, 24u32, 7236832840002447136i64)?;
            ops::i64_store(vm, 0, l47, 32u32, 7308604895910129257i64)?;
            ops::i64_store(vm, 0, l47, 40u32, 7021147438901719155i64)?;
            ops::i64_store(vm, 0, l47, 48u32, 8441751685111507060i64)?;
            ops::i32_store8(vm, 0, l47, 56u32, 115i32)?;
            ops::i32_store8(vm, 0, l47, 57u32, 101i32)?;
            ops::i32_store8(vm, 0, l47, 58u32, 32i32)?;
            l48 = l47;
            l49 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
            l50 = s_i32_1;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l50, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l50, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l50, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l50, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l50, 20u32, 32i32)?;
            l51 = l50;
            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
            l52 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l53, 16u32, l48)?;
            ops::i32_store(vm, 0, l53, 20u32, l49)?;
            ops::i32_store(vm, 0, l53, 24u32, l51)?;
            ops::i32_store(vm, 0, l53, 28u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l46, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l55 = s_i32_0;
            ops::i32_store8(vm, 0, l55, 0u32, l40)?;
            ops::i32_store(vm, 0, l55, 4u32, l42)?;
            ops::i32_store(vm, 0, l55, 8u32, l44)?;
            ops::i64_store(vm, 0, l55, 16u32, l45)?;
            ops::i32_store(vm, 0, l55, 24u32, l54)?;
            l56 = l55;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l56);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l58 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            l63 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l58)?;
            ops::i32_store(vm, 0, l65, 4u32, l60)?;
            ops::i32_store(vm, 0, l65, 8u32, l62)?;
            ops::i64_store(vm, 0, l65, 16u32, l63)?;
            ops::i32_store(vm, 0, l65, 24u32, l64)?;
            l66 = l65;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l66);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 32i64, host)?;
    l67 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l67, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l67, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l67, s_i32_1, host)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 8i64, host)?;
    l68 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, 1i64, host)?;
    l69 = s_i64_0;
    l70 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 13usize, l0, l69, 0i64, 0i32, host)?;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i64_0 = ops::i64_load(vm, 0, l71, 16u32)?;
                    l77 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l71, 24u32)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l72)?;
                    ops::i32_store(vm, 0, l79, 4u32, l74)?;
                    ops::i32_store(vm, 0, l79, 8u32, l76)?;
                    ops::i64_store(vm, 0, l79, 16u32, l77)?;
                    ops::i32_store(vm, 0, l79, 24u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l80);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l71, 16u32)?;
            l69 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i64_ge_u(l69, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l81 = 0i32;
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
                    l85 = l84;
                    l86 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 50i32, host)?;
                    l88 = s_i32_1;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l88, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l88, 24u32, 7575097889919412000i64)?;
                    ops::i64_store(vm, 0, l88, 32u32, 8391086215229567085i64)?;
                    ops::i64_store(vm, 0, l88, 40u32, 6998707544847053409i64)?;
                    ops::i32_store8(vm, 0, l88, 48u32, 116i32)?;
                    ops::i32_store8(vm, 0, l88, 49u32, 32i32)?;
                    l89 = l88;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
                    l90 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l91 = s_i32_1;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l91, 16u32, l89)?;
                    ops::i32_store(vm, 0, l91, 20u32, l90)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l87, l91, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l81)?;
                    ops::i32_store(vm, 0, l93, 4u32, l83)?;
                    ops::i32_store(vm, 0, l93, 8u32, l85)?;
                    ops::i64_store(vm, 0, l93, 16u32, l86)?;
                    ops::i32_store(vm, 0, l93, 24u32, l92)?;
                    l94 = l93;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l94);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l69, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l69, 1i64, host)?;
                    l69 = s_i64_0;
                    vm.deduct_1(host)?;
                    break 'blk_5;
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            'blk_10: {
                if s_i32_0 != 0 {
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
                    l101 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l103 = s_i32_1;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l103, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l103, 24u32, 7310593918082312480i64)?;
                    ops::i32_store8(vm, 0, l103, 32u32, 100i32)?;
                    ops::i32_store8(vm, 0, l103, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l103, 34u32, 115i32)?;
                    ops::i32_store8(vm, 0, l103, 35u32, 121i32)?;
                    ops::i32_store8(vm, 0, l103, 36u32, 109i32)?;
                    ops::i32_store8(vm, 0, l103, 37u32, 98i32)?;
                    ops::i32_store8(vm, 0, l103, 38u32, 111i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l104 = s_i32_2;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l104, 16u32, 8007511657925189740i64)?;
                    ops::i64_store(vm, 0, l104, 24u32, 7955925570702221426i64)?;
                    ops::i32_store8(vm, 0, l104, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l104, 33u32, 39i32)?;
                    ops::i32_store8(vm, 0, l104, 34u32, 117i32)?;
                    ops::i32_store8(vm, 0, l104, 35u32, 115i32)?;
                    ops::i32_store8(vm, 0, l104, 36u32, 101i32)?;
                    ops::i32_store8(vm, 0, l104, 37u32, 39i32)?;
                    ops::i32_store8(vm, 0, l104, 38u32, 32i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
                    l105 = s_i32_3;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l105, 16u32, 97i32)?;
                    ops::i32_store8(vm, 0, l105, 17u32, 116i32)?;
                    ops::i32_store8(vm, 0, l105, 18u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l104, l105, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l103, s_i32_2, host)?;
                    l106 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l95, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l95, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
                    l107 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l108 = s_i32_1;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l108, 16u32, l106)?;
                    ops::i32_store(vm, 0, l108, 20u32, l107)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l102, l108, host)?;
                    l109 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store8(vm, 0, l110, 0u32, l96)?;
                    ops::i32_store(vm, 0, l110, 4u32, l98)?;
                    ops::i32_store(vm, 0, l110, 8u32, l100)?;
                    ops::i64_store(vm, 0, l110, 16u32, l101)?;
                    ops::i32_store(vm, 0, l110, 24u32, l109)?;
                    l111 = l110;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l111);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
            l112 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l113 = s_i32_1;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l113, 16u32, 42i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l112, l113, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l114 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    l116 = l115;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l117 = s_i32_0;
                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                    l118 = l117;
                    l119 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l121 = s_i32_1;
                    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                    ops::i32_store(vm, 0, l121, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l121, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l121, 16u32, 7237954630652291415i64)?;
                    ops::i64_store(vm, 0, l121, 24u32, 7575097889919412000i64)?;
                    ops::i32_store8(vm, 0, l121, 32u32, 109i32)?;
                    ops::i32_store8(vm, 0, l121, 33u32, 112i32)?;
                    ops::i32_store8(vm, 0, l121, 34u32, 111i32)?;
                    ops::i32_store8(vm, 0, l121, 35u32, 114i32)?;
                    ops::i32_store8(vm, 0, l121, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l121, 37u32, 115i32)?;
                    ops::i32_store8(vm, 0, l121, 38u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
                    l122 = s_i32_2;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l122, 16u32, 7022072122761900641i64)?;
                    ops::i64_store(vm, 0, l122, 24u32, 6998704207892016236i64)?;
                    ops::i32_store8(vm, 0, l122, 32u32, 116i32)?;
                    ops::i32_store8(vm, 0, l122, 33u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l121, l122, host)?;
                    l123 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l95, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l95, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
                    l124 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l125 = s_i32_1;
                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                    ops::i32_store(vm, 0, l125, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l125, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l125, 16u32, l123)?;
                    ops::i32_store(vm, 0, l125, 20u32, l124)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l120, l125, host)?;
                    l126 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store8(vm, 0, l127, 0u32, l114)?;
                    ops::i32_store(vm, 0, l127, 4u32, l116)?;
                    ops::i32_store(vm, 0, l127, 8u32, l118)?;
                    ops::i64_store(vm, 0, l127, 16u32, l119)?;
                    ops::i32_store(vm, 0, l127, 24u32, l126)?;
                    l128 = l127;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l128);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l69, 1i64, host)?;
            l69 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l67, s_i32_1, host)?;
            l129 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l131 = s_i32_0;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            l130 = l131;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l132 = s_i32_1;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l132, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l132, 17u32, 99i32)?;
            ops::i32_store8(vm, 0, l132, 18u32, 47i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l112, l132, host)?;
            l133 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l133, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l133, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
                    l134 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l135 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l136 = s_i32_0;
                            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                            l137 = l136;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                            l139 = l138;
                            l140 = l69;
                            s_i32_0 = ops::i32_load(vm, 0, l134, 8u32)?;
                            l141 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store8(vm, 0, l142, 0u32, l135)?;
                            ops::i32_store(vm, 0, l142, 4u32, l137)?;
                            ops::i32_store(vm, 0, l142, 8u32, l139)?;
                            ops::i64_store(vm, 0, l142, 16u32, l140)?;
                            ops::i32_store(vm, 0, l142, 24u32, l141)?;
                            l143 = l142;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l143);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l134, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l67, s_i32_1, host)?;
                } else {
                    s_i64_1 = ops::i64_load(vm, 0, l95, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l95, 32u32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
                    l144 = s_i32_3;
                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                    ops::i32_store(vm, 0, l144, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l144, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l144, 16u32, 7234316411285302633i64)?;
                    ops::i32_store8(vm, 0, l144, 24u32, 32i32)?;
                    ops::i32_store8(vm, 0, l144, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l144, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l144, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l144, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 20usize, l112, s_i64_1, s_i64_2, l144, host)?;
                    l145 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l145, 4u32)?;
                    'blk_14: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l146 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l147 = s_i32_0;
                            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                            ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                            l148 = l147;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l149 = s_i32_0;
                            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                            l150 = l149;
                            l151 = l69;
                            l152 = l145;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l153 = s_i32_0;
                            ops::i32_store8(vm, 0, l153, 0u32, l146)?;
                            ops::i32_store(vm, 0, l153, 4u32, l148)?;
                            ops::i32_store(vm, 0, l153, 8u32, l150)?;
                            ops::i64_store(vm, 0, l153, 16u32, l151)?;
                            ops::i32_store(vm, 0, l153, 24u32, l152)?;
                            l154 = l153;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l154);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l112, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l67, s_i32_1, host)?;
                    l129 = 1i32;
                    l130 = l112;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l0, l69, host)?;
            l155 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l155, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l155, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                            l156 = s_i32_1;
                            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                            ops::i32_store(vm, 0, l156, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l156, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l156, 16u32, 97i32)?;
                            ops::i32_store8(vm, 0, l156, 17u32, 115i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l156, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 13usize, l0, l69, 0i64, 0i32, host)?;
                    l157 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l157, 0u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l158 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l159 = s_i32_0;
                            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                            ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                            l160 = l159;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l161 = s_i32_0;
                            ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                            ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                            l162 = l161;
                            s_i64_0 = ops::i64_load(vm, 0, l157, 16u32)?;
                            l163 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l157, 24u32)?;
                            l164 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l165 = s_i32_0;
                            ops::i32_store8(vm, 0, l165, 0u32, l158)?;
                            ops::i32_store(vm, 0, l165, 4u32, l160)?;
                            ops::i32_store(vm, 0, l165, 8u32, l162)?;
                            ops::i64_store(vm, 0, l165, 16u32, l163)?;
                            ops::i32_store(vm, 0, l165, 24u32, l164)?;
                            l166 = l165;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            vm.deduct_1(host)?;
                            return Ok(l166);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l157, 16u32)?;
                    l167 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l167, host)?;
                    l168 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l167, 1i64, host)?;
                    l169 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_19: {
                        if ops::i64_ge_u(l169, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l170 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l171 = s_i32_0;
                            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                            l172 = l171;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                            l174 = l173;
                            l175 = l169;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l176 = s_i32_0;
                            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l177 = s_i32_1;
                            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                            ops::i32_store(vm, 0, l177, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l177, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l177, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l177, 24u32, 7575181435454906656i64)?;
                            ops::i32_store8(vm, 0, l177, 32u32, 100i32)?;
                            ops::i32_store8(vm, 0, l177, 33u32, 101i32)?;
                            ops::i32_store8(vm, 0, l177, 34u32, 110i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l178 = s_i32_2;
                            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                            ops::i32_store(vm, 0, l178, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l178, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l178, 16u32, 6998719600819333492i64)?;
                            ops::i64_store(vm, 0, l178, 24u32, 8313969407414334566i64)?;
                            ops::i32_store8(vm, 0, l178, 32u32, 39i32)?;
                            ops::i32_store8(vm, 0, l178, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l178, 34u32, 97i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                            l179 = s_i32_3;
                            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
                            ops::i32_store(vm, 0, l179, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l179, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l179, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l179, 17u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l178, l179, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l177, s_i32_2, host)?;
                            l180 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l168, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l168, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
                            l181 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l182 = s_i32_1;
                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                            ops::i32_store(vm, 0, l182, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l182, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l182, 16u32, l180)?;
                            ops::i32_store(vm, 0, l182, 20u32, l181)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l176, l182, host)?;
                            l183 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l184 = s_i32_0;
                            ops::i32_store8(vm, 0, l184, 0u32, l170)?;
                            ops::i32_store(vm, 0, l184, 4u32, l172)?;
                            ops::i32_store(vm, 0, l184, 8u32, l174)?;
                            ops::i64_store(vm, 0, l184, 16u32, l175)?;
                            ops::i32_store(vm, 0, l184, 24u32, l183)?;
                            l185 = l184;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l185);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l169, host)?;
                    l186 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l186, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l187 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l188 = s_i32_0;
                            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                            l189 = l188;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l190 = s_i32_0;
                            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
                            ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
                            l191 = l190;
                            l192 = l169;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l193 = s_i32_0;
                            ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                            ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l194 = s_i32_1;
                            ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                            ops::i32_store(vm, 0, l194, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l194, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l194, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l194, 24u32, 7575181435454906656i64)?;
                            ops::i32_store8(vm, 0, l194, 32u32, 100i32)?;
                            ops::i32_store8(vm, 0, l194, 33u32, 101i32)?;
                            ops::i32_store8(vm, 0, l194, 34u32, 110i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l195 = s_i32_2;
                            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                            ops::i32_store(vm, 0, l195, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l195, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l195, 16u32, 6998719600819333492i64)?;
                            ops::i64_store(vm, 0, l195, 24u32, 8313969407414334566i64)?;
                            ops::i32_store8(vm, 0, l195, 32u32, 39i32)?;
                            ops::i32_store8(vm, 0, l195, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l195, 34u32, 97i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                            l196 = s_i32_3;
                            ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                            ops::i32_store(vm, 0, l196, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l196, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l196, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l196, 17u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l195, l196, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l194, s_i32_2, host)?;
                            l197 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l186, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l186, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
                            l198 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l199 = s_i32_1;
                            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                            ops::i32_store(vm, 0, l199, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l199, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l199, 16u32, l197)?;
                            ops::i32_store(vm, 0, l199, 20u32, l198)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l193, l199, host)?;
                            l200 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l201 = s_i32_0;
                            ops::i32_store8(vm, 0, l201, 0u32, l187)?;
                            ops::i32_store(vm, 0, l201, 4u32, l189)?;
                            ops::i32_store(vm, 0, l201, 8u32, l191)?;
                            ops::i64_store(vm, 0, l201, 16u32, l192)?;
                            ops::i32_store(vm, 0, l201, 24u32, l200)?;
                            l202 = l201;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l202);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l186, 4u32)?;
                    l203 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l186, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l186, 32u32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l204 = s_i32_3;
                    ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                    ops::i32_store(vm, 0, l204, 4u32, 12i32)?;
                    ops::i32_store(vm, 0, l204, 8u32, 12i32)?;
                    ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l204, 16u32, 6998721855778483561i64)?;
                    ops::i32_store8(vm, 0, l204, 24u32, 108i32)?;
                    ops::i32_store8(vm, 0, l204, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l204, 26u32, 97i32)?;
                    ops::i32_store8(vm, 0, l204, 27u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 20usize, l203, s_i64_1, s_i64_2, l204, host)?;
                    l205 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l205, 4u32)?;
                    'blk_21: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l206 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l207 = s_i32_0;
                            ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
                            ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
                            l208 = l207;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l209 = s_i32_0;
                            ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
                            ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
                            l210 = l209;
                            l211 = l169;
                            l212 = l205;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l213 = s_i32_0;
                            ops::i32_store8(vm, 0, l213, 0u32, l206)?;
                            ops::i32_store(vm, 0, l213, 4u32, l208)?;
                            ops::i32_store(vm, 0, l213, 8u32, l210)?;
                            ops::i64_store(vm, 0, l213, 16u32, l211)?;
                            ops::i32_store(vm, 0, l213, 24u32, l212)?;
                            l214 = l213;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l214);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l203, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l67, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l68, l203, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l169, 1i64, host)?;
                    l69 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l67, s_i32_1, host)?;
                    'blk_22: {
                        if l129 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l68, l130, host)?;
                        } else {
                        }
                    }
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l70, 1i64, host)?;
            l70 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    'blk_23: {
        if ops::i64_eq(l70, 0i64) != 0 {
            l215 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l216 = s_i32_0;
            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
            ops::i32_store(vm, 0, l216, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l216, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
            l217 = l216;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l218 = s_i32_0;
            ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
            ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
            l219 = l218;
            l220 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l221 = s_i32_0;
            ops::i32_store(vm, 0, l221, 0u32, ops::i32_add(l221, 16i32))?;
            ops::i32_store(vm, 0, l221, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l221, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l221, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
            l222 = s_i32_1;
            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
            ops::i32_store(vm, 0, l222, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l222, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l222, 16u32, 8441751732545940805i64)?;
            ops::i64_store(vm, 0, l222, 24u32, 8030038433880040819i64)?;
            ops::i64_store(vm, 0, l222, 32u32, 2338621003134956658i64)?;
            ops::i32_store8(vm, 0, l222, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l222, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l222, 42u32, 32i32)?;
            l223 = l222;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
            l224 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l225 = s_i32_1;
            ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
            ops::i32_store(vm, 0, l225, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l225, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l225, 16u32, l223)?;
            ops::i32_store(vm, 0, l225, 20u32, l224)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l221, l225, host)?;
            l226 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l227 = s_i32_0;
            ops::i32_store8(vm, 0, l227, 0u32, l215)?;
            ops::i32_store(vm, 0, l227, 4u32, l217)?;
            ops::i32_store(vm, 0, l227, 8u32, l219)?;
            ops::i64_store(vm, 0, l227, 16u32, l220)?;
            ops::i32_store(vm, 0, l227, 24u32, l226)?;
            l228 = l227;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l228);
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 33i32, host)?;
    l229 = s_i32_2;
    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
    ops::i32_store(vm, 0, l229, 4u32, 17i32)?;
    ops::i32_store(vm, 0, l229, 8u32, 17i32)?;
    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l229, 16u32, 8441751702229771873i64)?;
    ops::i64_store(vm, 0, l229, 24u32, 9016257229872981363i64)?;
    ops::i32_store8(vm, 0, l229, 32u32, 39i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l0, l69, l229, host)?;
    l230 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l230, 0u32)?;
    'blk_24: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l231 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l232 = s_i32_0;
            ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
            ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
            l233 = l232;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l234 = s_i32_0;
            ops::i32_store(vm, 0, l234, 0u32, ops::i32_add(l234, 16i32))?;
            ops::i32_store(vm, 0, l234, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l234, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l234, 12u32, 1i32)?;
            l235 = l234;
            s_i64_0 = ops::i64_load(vm, 0, l230, 24u32)?;
            l236 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l230, 32u32)?;
            l237 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l238 = s_i32_0;
            ops::i32_store8(vm, 0, l238, 0u32, l231)?;
            ops::i32_store(vm, 0, l238, 4u32, l233)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l238, 8u32, l235)?;
            ops::i64_store(vm, 0, l238, 16u32, l236)?;
            ops::i32_store(vm, 0, l238, 24u32, l237)?;
            l239 = l238;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l239);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l67, s_i32_1, host)?;
    l240 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l67, host)?;
    l241 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l68, host)?;
    l242 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l230, 24u32)?;
    l243 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l244 = s_i32_0;
    ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
    ops::i32_store(vm, 0, l244, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l244, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
    l245 = l244;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l246 = s_i32_0;
    ops::i32_store8(vm, 0, l246, 0u32, l240)?;
    ops::i32_store(vm, 0, l246, 4u32, l241)?;
    ops::i32_store(vm, 0, l246, 8u32, l242)?;
    ops::i64_store(vm, 0, l246, 16u32, l243)?;
    ops::i32_store(vm, 0, l246, 24u32, l245)?;
    l247 = l246;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l247);
    }

    #[inline(never)]
    pub fn f_d91b93809008(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, p7: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = p6;
    let mut l7: i64 = p7;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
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
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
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
    let mut l96: i64 = 0i64;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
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
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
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
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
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
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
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
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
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
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i64 = 0i64;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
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
    l8 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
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
            l13 = l9;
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
            ops::i64_store(vm, 0, l15, 24u32, 8386676065534420768i64)?;
            ops::i64_store(vm, 0, l15, 32u32, 4196903423216335904i64)?;
            ops::i64_store(vm, 0, l15, 40u32, 8243105062447489063i64)?;
            ops::i32_store8(vm, 0, l15, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l15, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l15, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 51u32, 32i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l10)?;
            ops::i32_store(vm, 0, l20, 4u32, l12)?;
            ops::i64_store(vm, 0, l20, 8u32, l13)?;
            ops::i32_store(vm, 0, l20, 16u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l21);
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
            l26 = l9;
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
            ops::i64_store(vm, 0, l28, 24u32, 8386676065534420768i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 4196903423216335904i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 8243105062447489063i64)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l23)?;
            ops::i32_store(vm, 0, l33, 4u32, l25)?;
            ops::i64_store(vm, 0, l33, 8u32, l26)?;
            ops::i32_store(vm, 0, l33, 16u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l35 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l36 = s_i32_1;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l36, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            l41 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l43 = s_i32_1;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l43, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l43, 32u32, 7166760226503291493i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l43, 40u32, 7598819853036232820i64)?;
            ops::i32_store8(vm, 0, l43, 48u32, 102i32)?;
            ops::i32_store8(vm, 0, l43, 49u32, 105i32)?;
            ops::i32_store8(vm, 0, l43, 50u32, 101i32)?;
            ops::i32_store8(vm, 0, l43, 51u32, 114i32)?;
            ops::i32_store8(vm, 0, l43, 52u32, 32i32)?;
            ops::i32_store8(vm, 0, l43, 53u32, 39i32)?;
            l44 = l43;
            l45 = l35;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l46 = s_i32_1;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l46, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l46, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l46, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l46, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l46, 20u32, 32i32)?;
            l47 = l46;
            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l48 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l49 = s_i32_1;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l49, 16u32, l44)?;
            ops::i32_store(vm, 0, l49, 20u32, l45)?;
            ops::i32_store(vm, 0, l49, 24u32, l47)?;
            ops::i32_store(vm, 0, l49, 28u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, l49, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l38)?;
            ops::i32_store(vm, 0, l51, 4u32, l40)?;
            ops::i64_store(vm, 0, l51, 8u32, l41)?;
            ops::i32_store(vm, 0, l51, 16u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
    l53 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l54 = s_i32_3;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l54, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l54, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l54, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l54, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l54, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l53, s_i64_1, s_i64_2, l54, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
    'blk_4: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            l59 = l9;
            l60 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l56)?;
            ops::i32_store(vm, 0, l61, 4u32, l58)?;
            ops::i64_store(vm, 0, l61, 8u32, l59)?;
            ops::i32_store(vm, 0, l61, 16u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l62);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l22, 24u32)?;
    l63 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l9, 1i64, host)?;
    l64 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 8i64, host)?;
    l65 = s_i32_0;
    l66 = 0i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l64, host)?;
    l67 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l67, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, l63);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, l64, 0i64, 0i32, host)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    s_i64_0 = ops::i64_load(vm, 0, l68, 16u32)?;
                    l72 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 24u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store8(vm, 0, l74, 0u32, l69)?;
                    ops::i32_store(vm, 0, l74, 4u32, l71)?;
                    ops::i64_store(vm, 0, l74, 8u32, l72)?;
                    ops::i32_store(vm, 0, l74, 16u32, l73)?;
                    l75 = l74;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l75);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l68, 16u32)?;
            l64 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l64, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l64, host)?;
                    l76 = s_i32_0;
                    l77 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    l79 = l78;
                    l80 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
                    l82 = s_i32_1;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 29i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 29i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l82, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l82, 24u32, 6998637239414580325i64)?;
                    ops::i64_store(vm, 0, l82, 32u32, 8391093551033054310i64)?;
                    ops::i32_store8(vm, 0, l82, 40u32, 114i32)?;
                    ops::i32_store8(vm, 0, l82, 41u32, 117i32)?;
                    ops::i32_store8(vm, 0, l82, 42u32, 99i32)?;
                    ops::i32_store8(vm, 0, l82, 43u32, 116i32)?;
                    ops::i32_store8(vm, 0, l82, 44u32, 32i32)?;
                    l83 = l82;
                    l84 = l53;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                    l85 = s_i32_1;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l85, 16u32, 58i32)?;
                    ops::i32_store8(vm, 0, l85, 17u32, 39i32)?;
                    ops::i32_store8(vm, 0, l85, 18u32, 32i32)?;
                    ops::i32_store8(vm, 0, l85, 19u32, 97i32)?;
                    ops::i32_store8(vm, 0, l85, 20u32, 116i32)?;
                    ops::i32_store8(vm, 0, l85, 21u32, 32i32)?;
                    l86 = l85;
                    s_i64_1 = ops::i64_load(vm, 0, l76, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l76, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
                    l87 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l88 = s_i32_1;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l88, 16u32, l83)?;
                    ops::i32_store(vm, 0, l88, 20u32, l84)?;
                    ops::i32_store(vm, 0, l88, 24u32, l86)?;
                    ops::i32_store(vm, 0, l88, 28u32, l87)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l81, l88, host)?;
                    l89 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store8(vm, 0, l90, 0u32, l77)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l90, 4u32, l79)?;
                    ops::i64_store(vm, 0, l90, 8u32, l80)?;
                    ops::i32_store(vm, 0, l90, 16u32, l89)?;
                    l91 = l90;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l91);
                } else {
                }
            }
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(1i32) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, l64, 0i64, 0i32, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l93 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                            l95 = l94;
                            s_i64_0 = ops::i64_load(vm, 0, l92, 16u32)?;
                            l96 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l92, 24u32)?;
                            l97 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store8(vm, 0, l98, 0u32, l93)?;
                            ops::i32_store(vm, 0, l98, 4u32, l95)?;
                            ops::i64_store(vm, 0, l98, 8u32, l96)?;
                            ops::i32_store(vm, 0, l98, 16u32, l97)?;
                            l99 = l98;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l99);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l92, 16u32)?;
                    l64 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_13: {
                        if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l100 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l101 = s_i32_0;
                            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                            l102 = l101;
                            l103 = l64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l105 = s_i32_1;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l105, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l105, 24u32, 8028901225442191136i64)?;
                            ops::i32_store8(vm, 0, l105, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l105, 33u32, 105i32)?;
                            ops::i32_store8(vm, 0, l105, 34u32, 110i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                            l106 = s_i32_2;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 17i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 17i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l106, 16u32, 7308895159698661479i64)?;
                            ops::i64_store(vm, 0, l106, 24u32, 8386676065534420768i64)?;
                            ops::i32_store8(vm, 0, l106, 32u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l105, l106, host)?;
                            l107 = s_i32_1;
                            l108 = l53;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l109 = s_i32_1;
                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                            ops::i32_store(vm, 0, l109, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l109, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l109, 16u32, 8390876208520243002i64)?;
                            ops::i32_store8(vm, 0, l109, 24u32, 105i32)?;
                            ops::i32_store8(vm, 0, l109, 25u32, 110i32)?;
                            ops::i32_store8(vm, 0, l109, 26u32, 103i32)?;
                            ops::i32_store8(vm, 0, l109, 27u32, 32i32)?;
                            ops::i32_store8(vm, 0, l109, 28u32, 97i32)?;
                            ops::i32_store8(vm, 0, l109, 29u32, 116i32)?;
                            ops::i32_store8(vm, 0, l109, 30u32, 32i32)?;
                            l110 = l109;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
                            l111 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l112 = s_i32_1;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l112, 16u32, l107)?;
                            ops::i32_store(vm, 0, l112, 20u32, l108)?;
                            ops::i32_store(vm, 0, l112, 24u32, l110)?;
                            ops::i32_store(vm, 0, l112, 28u32, l111)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l104, l112, host)?;
                            l113 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            vm.deduct_1(host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l100)?;
                            ops::i32_store(vm, 0, l114, 4u32, l102)?;
                            ops::i64_store(vm, 0, l114, 8u32, l103)?;
                            ops::i32_store(vm, 0, l114, 16u32, l113)?;
                            l115 = l114;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l115);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l64, host)?;
                    l116 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l116, 24u32)?;
                    'blk_15: {
                        if ops::i64_ne(s_i64_0, l63) != 0 {
                            l117 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l118 = s_i32_0;
                            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                            l119 = l118;
                            l120 = l64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l122 = s_i32_1;
                            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                            ops::i32_store(vm, 0, l122, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l122, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l122, 16u32, 7596496602415265101i64)?;
                            ops::i64_store(vm, 0, l122, 24u32, 8462954687709078894i64)?;
                            ops::i32_store8(vm, 0, l122, 32u32, 99i32)?;
                            ops::i32_store8(vm, 0, l122, 33u32, 116i32)?;
                            ops::i32_store8(vm, 0, l122, 34u32, 32i32)?;
                            l123 = l122;
                            l124 = l53;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l125 = s_i32_1;
                            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                            ops::i32_store(vm, 0, l125, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l125, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l125, 16u32, 2338621054691321658i64)?;
                            ops::i64_store(vm, 0, l125, 24u32, 7018051214157900912i64)?;
                            ops::i32_store8(vm, 0, l125, 32u32, 99i32)?;
                            ops::i32_store8(vm, 0, l125, 33u32, 104i32)?;
                            ops::i32_store8(vm, 0, l125, 34u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l126 = s_i32_2;
                            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                            ops::i32_store(vm, 0, l126, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l126, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l126, 16u32, 8751655591575120230i64)?;
                            ops::i64_store(vm, 0, l126, 24u32, 8388271439637144944i64)?;
                            ops::i32_store8(vm, 0, l126, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l126, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l126, 34u32, 111i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l127 = s_i32_3;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 16i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 16i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l127, 16u32, 7954874742192762487i64)?;
                            ops::i64_store(vm, 0, l127, 24u32, 7308895158389728628i64)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l126, l127, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l125, s_i32_2, host)?;
                            l128 = s_i32_1;
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l129 = s_i32_1;
                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                            ops::i32_store(vm, 0, l129, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l129, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l129, 16u32, l123)?;
                            ops::i32_store(vm, 0, l129, 20u32, l124)?;
                            ops::i32_store(vm, 0, l129, 24u32, l128)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l121, l129, host)?;
                            l130 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l131 = s_i32_0;
                            ops::i32_store8(vm, 0, l131, 0u32, l117)?;
                            ops::i32_store(vm, 0, l131, 4u32, l119)?;
                            ops::i64_store(vm, 0, l131, 8u32, l120)?;
                            ops::i32_store(vm, 0, l131, 16u32, l130)?;
                            l132 = l131;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l132);
                        } else {
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
                    l133 = s_i32_2;
                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                    ops::i32_store(vm, 0, l133, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l133, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l133, 16u32, 7957695015293251440i64)?;
                    ops::i64_store(vm, 0, l133, 24u32, 7166760226503289953i64)?;
                    ops::i64_store(vm, 0, l133, 32u32, 8367816129564057716i64)?;
                    ops::i32_store8(vm, 0, l133, 40u32, 121i32)?;
                    ops::i32_store8(vm, 0, l133, 41u32, 112i32)?;
                    ops::i32_store8(vm, 0, l133, 42u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l0, l64, l133, host)?;
                    l134 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l135 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l136 = s_i32_0;
                            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                            l137 = l136;
                            s_i64_0 = ops::i64_load(vm, 0, l134, 16u32)?;
                            l138 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l134, 24u32)?;
                            l139 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l140 = s_i32_0;
                            ops::i32_store8(vm, 0, l140, 0u32, l135)?;
                            ops::i32_store(vm, 0, l140, 4u32, l137)?;
                            ops::i64_store(vm, 0, l140, 8u32, l138)?;
                            ops::i32_store(vm, 0, l140, 16u32, l139)?;
                            l141 = l140;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l141);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l134, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l65, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l66, 1i64, host)?;
                    l66 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l134, 16u32)?;
                    l64 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            'blk_17: {
                if ops::i64_eq(l66, 0i64) != 0 {
                    l142 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l143 = s_i32_0;
                    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                    ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                    l144 = l143;
                    l145 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l147 = s_i32_1;
                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                    ops::i32_store(vm, 0, l147, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l147, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l147, 16u32, 2819364891623452233i64)?;
                    ops::i32_store8(vm, 0, l147, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l147, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l147, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l147, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l147, 28u32, 99i32)?;
                    ops::i32_store8(vm, 0, l147, 29u32, 116i32)?;
                    ops::i32_store8(vm, 0, l147, 30u32, 32i32)?;
                    l148 = l147;
                    l149 = l53;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                    l150 = s_i32_1;
                    ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                    ops::i32_store(vm, 0, l150, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l150, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l150, 16u32, 58i32)?;
                    ops::i32_store8(vm, 0, l150, 17u32, 39i32)?;
                    ops::i32_store8(vm, 0, l150, 18u32, 32i32)?;
                    ops::i32_store8(vm, 0, l150, 19u32, 97i32)?;
                    ops::i32_store8(vm, 0, l150, 20u32, 116i32)?;
                    ops::i32_store8(vm, 0, l150, 21u32, 32i32)?;
                    l151 = l150;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
                    l152 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
                    l153 = s_i32_1;
                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                    ops::i32_store(vm, 0, l153, 4u32, 37i32)?;
                    ops::i32_store(vm, 0, l153, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l153, 16u32, 7306000180027157792i64)?;
                    ops::i64_store(vm, 0, l153, 24u32, 8386019601223347299i64)?;
                    ops::i64_store(vm, 0, l153, 32u32, 8007528176368839712i64)?;
                    ops::i64_store(vm, 0, l153, 40u32, 7236270204636915054i64)?;
                    ops::i32_store8(vm, 0, l153, 48u32, 32i32)?;
                    ops::i32_store8(vm, 0, l153, 49u32, 116i32)?;
                    ops::i32_store8(vm, 0, l153, 50u32, 121i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l153, 51u32, 112i32)?;
                    ops::i32_store8(vm, 0, l153, 52u32, 101i32)?;
                    l154 = l153;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l155 = s_i32_1;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l155, 16u32, l148)?;
                    ops::i32_store(vm, 0, l155, 20u32, l149)?;
                    ops::i32_store(vm, 0, l155, 24u32, l151)?;
                    ops::i32_store(vm, 0, l155, 28u32, l152)?;
                    ops::i32_store(vm, 0, l155, 32u32, l154)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l146, l155, host)?;
                    l156 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store8(vm, 0, l157, 0u32, l142)?;
                    ops::i32_store(vm, 0, l157, 4u32, l144)?;
                    ops::i64_store(vm, 0, l157, 8u32, l145)?;
                    ops::i32_store(vm, 0, l157, 16u32, l156)?;
                    l158 = l157;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l158);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l159 = s_i32_2;
            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
            ops::i32_store(vm, 0, l159, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l159, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l159, 16u32, 7955925892427179617i64)?;
            ops::i64_store(vm, 0, l159, 24u32, 8391093550815537516i64)?;
            ops::i64_store(vm, 0, l159, 32u32, 7305999849330275698i64)?;
            ops::i64_store(vm, 0, l159, 40u32, 8028075772644256867i64)?;
            ops::i32_store8(vm, 0, l159, 48u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l0, l64, l159, host)?;
            l160 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l160, 0u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l161 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l162 = s_i32_0;
                    ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                    ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                    l163 = l162;
                    s_i64_0 = ops::i64_load(vm, 0, l160, 24u32)?;
                    l164 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l160, 32u32)?;
                    l165 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store8(vm, 0, l166, 0u32, l161)?;
                    ops::i32_store(vm, 0, l166, 4u32, l163)?;
                    ops::i64_store(vm, 0, l166, 8u32, l164)?;
                    ops::i32_store(vm, 0, l166, 16u32, l165)?;
                    l167 = l166;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l167);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l160, 24u32)?;
            l64 = s_i64_0;
        } else {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l7, 4i64, host)?;
            l168 = s_i64_0;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(1i32) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, l64, l7, 0i32, host)?;
                    l169 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
                    'blk_21: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l170 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l171 = s_i32_0;
                            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                            l172 = l171;
                            s_i64_0 = ops::i64_load(vm, 0, l169, 16u32)?;
                            l173 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l169, 24u32)?;
                            l174 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l175 = s_i32_0;
                            ops::i32_store8(vm, 0, l175, 0u32, l170)?;
                            ops::i32_store(vm, 0, l175, 4u32, l172)?;
                            ops::i64_store(vm, 0, l175, 8u32, l173)?;
                            ops::i32_store(vm, 0, l175, 16u32, l174)?;
                            l176 = l175;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l176);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l169, 16u32)?;
                    l64 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_22: {
                        if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            break 'blk_19;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l64, host)?;
                    l177 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l177, 32u32)?;
                    'blk_23: {
                        if ops::i64_le_u(s_i64_0, l7) != 0 {
                            break 'blk_19;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l177, 32u32)?;
                    'blk_24: {
                        if ops::i64_ne(s_i64_0, l168) != 0 {
                            l178 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l179 = s_i32_0;
                            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
                            ops::i32_store(vm, 0, l179, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l179, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
                            l180 = l179;
                            l181 = l64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l182 = s_i32_0;
                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                            ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                            l183 = s_i32_1;
                            ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
                            ops::i32_store(vm, 0, l183, 4u32, 23i32)?;
                            ops::i32_store(vm, 0, l183, 8u32, 23i32)?;
                            ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l183, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l183, 24u32, 8386111998636879465i64)?;
                            ops::i32_store8(vm, 0, l183, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l183, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l183, 34u32, 110i32)?;
                            ops::i32_store8(vm, 0, l183, 35u32, 32i32)?;
                            ops::i32_store8(vm, 0, l183, 36u32, 97i32)?;
                            ops::i32_store8(vm, 0, l183, 37u32, 116i32)?;
                            ops::i32_store8(vm, 0, l183, 38u32, 32i32)?;
                            l184 = l183;
                            s_i64_1 = ops::i64_load(vm, 0, l177, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l177, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
                            l185 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l186 = s_i32_1;
                            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                            ops::i32_store(vm, 0, l186, 4u32, 16i32)?;
                            ops::i32_store(vm, 0, l186, 8u32, 16i32)?;
                            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l186, 16u32, 2334382385932429600i64)?;
                            ops::i64_store(vm, 0, l186, 24u32, 2338603462594687783i64)?;
                            l187 = l186;
                            l188 = l53;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                            l189 = s_i32_1;
                            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
                            ops::i32_store(vm, 0, l189, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l189, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l189, 16u32, 7162254444798156839i64)?;
                            ops::i64_store(vm, 0, l189, 24u32, 8461260271458215284i64)?;
                            ops::i32_store8(vm, 0, l189, 32u32, 109i32)?;
                            ops::i32_store8(vm, 0, l189, 33u32, 110i32)?;
                            ops::i32_store8(vm, 0, l189, 34u32, 32i32)?;
                            l190 = l189;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, l168, host)?;
                            l191 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l192 = s_i32_1;
                            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                            ops::i32_store(vm, 0, l192, 4u32, 15i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l192, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l192, 16u32, 2334111957543952428i64)?;
                            ops::i32_store8(vm, 0, l192, 24u32, 99i32)?;
                            ops::i32_store8(vm, 0, l192, 25u32, 111i32)?;
                            ops::i32_store8(vm, 0, l192, 26u32, 108i32)?;
                            ops::i32_store8(vm, 0, l192, 27u32, 117i32)?;
                            ops::i32_store8(vm, 0, l192, 28u32, 109i32)?;
                            ops::i32_store8(vm, 0, l192, 29u32, 110i32)?;
                            ops::i32_store8(vm, 0, l192, 30u32, 32i32)?;
                            l193 = l192;
                            s_i64_1 = ops::i64_load(vm, 0, l177, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, s_i64_1, host)?;
                            l194 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                            l195 = s_i32_1;
                            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                            ops::i32_store(vm, 0, l195, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l195, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l195, 16u32, 41i32)?;
                            l196 = l195;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
                            l197 = s_i32_1;
                            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                            ops::i32_store(vm, 0, l197, 4u32, 9i32)?;
                            ops::i32_store(vm, 0, l197, 8u32, 9i32)?;
                            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l197, 16u32, l184)?;
                            ops::i32_store(vm, 0, l197, 20u32, l185)?;
                            ops::i32_store(vm, 0, l197, 24u32, l187)?;
                            ops::i32_store(vm, 0, l197, 28u32, l188)?;
                            ops::i32_store(vm, 0, l197, 32u32, l190)?;
                            ops::i32_store(vm, 0, l197, 36u32, l191)?;
                            ops::i32_store(vm, 0, l197, 40u32, l193)?;
                            ops::i32_store(vm, 0, l197, 44u32, l194)?;
                            ops::i32_store(vm, 0, l197, 48u32, l196)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l182, l197, host)?;
                            l198 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l199 = s_i32_0;
                            ops::i32_store8(vm, 0, l199, 0u32, l178)?;
                            ops::i32_store(vm, 0, l199, 4u32, l180)?;
                            ops::i64_store(vm, 0, l199, 8u32, l181)?;
                            ops::i32_store(vm, 0, l199, 16u32, l198)?;
                            l200 = l199;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l200);
                        } else {
                        }
                    }
                    l201 = 0i64;
                    'blk_25: {
                        'blk_26: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(1i32) != 0 {
                                break 'blk_25;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, l64, l7, 0i32, host)?;
                            l202 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l202, 0u32)?;
                            'blk_27: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l203 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l204 = s_i32_0;
                                    ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                                    ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                                    l205 = l204;
                                    s_i64_0 = ops::i64_load(vm, 0, l202, 16u32)?;
                                    l206 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l202, 24u32)?;
                                    l207 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l208 = s_i32_0;
                                    ops::i32_store8(vm, 0, l208, 0u32, l203)?;
                                    ops::i32_store(vm, 0, l208, 4u32, l205)?;
                                    ops::i64_store(vm, 0, l208, 8u32, l206)?;
                                    ops::i32_store(vm, 0, l208, 16u32, l207)?;
                                    l209 = l208;
                                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                                    return Ok(l209);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l202, 16u32)?;
                            l64 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_28: {
                                if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l210 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l211 = s_i32_0;
                                    ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
                                    ops::i32_store(vm, 0, l211, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l211, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
                                    l212 = l211;
                                    l213 = l64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l214 = s_i32_0;
                                    ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
                                    ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                                    l215 = s_i32_1;
                                    ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
                                    ops::i32_store(vm, 0, l215, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l215, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l215, 16u32, 7234316346693023813i64)?;
                                    ops::i32_store8(vm, 0, l215, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l215, 25u32, 39i32)?;
                                    ops::i32_store8(vm, 0, l215, 26u32, 46i32)?;
                                    ops::i32_store8(vm, 0, l215, 27u32, 39i32)?;
                                    ops::i32_store8(vm, 0, l215, 28u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l215, 29u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l215, 30u32, 102i32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                                    l216 = s_i32_2;
                                    ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                                    ops::i32_store(vm, 0, l216, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l216, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l216, 16u32, 7810765016095942004i64)?;
                                    ops::i32_store8(vm, 0, l216, 24u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l216, 25u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l216, 26u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l216, 27u32, 121i32)?;
                                    ops::i32_store8(vm, 0, l216, 28u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l216, 29u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l216, 30u32, 32i32)?;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                                    l217 = s_i32_3;
                                    ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
                                    ops::i32_store(vm, 0, l217, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l217, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l217, 16u32, 2819364848674238057i64)?;
                                    ops::i32_store8(vm, 0, l217, 24u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l217, 25u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l217, 26u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l217, 27u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l217, 28u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l217, 29u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l217, 30u32, 32i32)?;
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l216, l217, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l215, s_i32_2, host)?;
                                    l218 = s_i32_1;
                                    l219 = l53;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                                    l220 = s_i32_1;
                                    ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
                                    ops::i32_store(vm, 0, l220, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l220, 8u32, 1i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l220, 16u32, 39i32)?;
                                    l221 = l220;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l222 = s_i32_1;
                                    ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                                    ops::i32_store(vm, 0, l222, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l222, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l222, 16u32, l218)?;
                                    ops::i32_store(vm, 0, l222, 20u32, l219)?;
                                    ops::i32_store(vm, 0, l222, 24u32, l221)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l214, l222, host)?;
                                    l223 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l224 = s_i32_0;
                                    ops::i32_store8(vm, 0, l224, 0u32, l210)?;
                                    ops::i32_store(vm, 0, l224, 4u32, l212)?;
                                    ops::i64_store(vm, 0, l224, 8u32, l213)?;
                                    ops::i32_store(vm, 0, l224, 16u32, l223)?;
                                    l225 = l224;
                                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                                    return Ok(l225);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l64, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l64, 1i64, host)?;
                                    l64 = s_i64_0;
                                    break 'blk_25;
                                } else {
                                }
                            }
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
                            l226 = s_i32_2;
                            ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
                            ops::i32_store(vm, 0, l226, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l226, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l226, 16u32, 7957695015293251440i64)?;
                            ops::i64_store(vm, 0, l226, 24u32, 7166760226503289953i64)?;
                            ops::i64_store(vm, 0, l226, 32u32, 8367816129564057716i64)?;
                            ops::i32_store8(vm, 0, l226, 40u32, 121i32)?;
                            ops::i32_store8(vm, 0, l226, 41u32, 112i32)?;
                            ops::i32_store8(vm, 0, l226, 42u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l0, l64, l226, host)?;
                            l227 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l227, 0u32)?;
                            'blk_30: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l228 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l229 = s_i32_0;
                                    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
                                    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
                                    l230 = l229;
                                    s_i64_0 = ops::i64_load(vm, 0, l227, 16u32)?;
                                    l231 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l227, 24u32)?;
                                    l232 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l233 = s_i32_0;
                                    ops::i32_store8(vm, 0, l233, 0u32, l228)?;
                                    ops::i32_store(vm, 0, l233, 4u32, l230)?;
                                    ops::i64_store(vm, 0, l233, 8u32, l231)?;
                                    ops::i32_store(vm, 0, l233, 16u32, l232)?;
                                    l234 = l233;
                                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                                    return Ok(l234);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l227, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l65, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l66, 1i64, host)?;
                            l66 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l201, 1i64, host)?;
                            l201 = s_i64_0;
                            s_i64_0 = ops::i64_load(vm, 0, l227, 16u32)?;
                            l64 = s_i64_0;
                            continue 'blk_26;
                            break 'blk_26;
                        }
                    }
                    'blk_31: {
                        if ops::i64_eq(l201, 0i64) != 0 {
                            l235 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l236 = s_i32_0;
                            ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
                            ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
                            l237 = l236;
                            l238 = l64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l239 = s_i32_0;
                            ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                            ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
                            l240 = s_i32_1;
                            ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                            ops::i32_store(vm, 0, l240, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l240, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l240, 16u32, 7594793527623576901i64)?;
                            ops::i64_store(vm, 0, l240, 24u32, 8386112018954087525i64)?;
                            ops::i64_store(vm, 0, l240, 32u32, 8386019665581010277i64)?;
                            ops::i32_store8(vm, 0, l240, 40u32, 32i32)?;
                            l241 = l240;
                            s_i64_1 = ops::i64_load(vm, 0, l177, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l177, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
                            l242 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l243 = s_i32_1;
                            ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                            ops::i32_store(vm, 0, l243, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l243, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l243, 16u32, l241)?;
                            ops::i32_store(vm, 0, l243, 20u32, l242)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l239, l243, host)?;
                            l244 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l245 = s_i32_0;
                            ops::i32_store8(vm, 0, l245, 0u32, l235)?;
                            ops::i32_store(vm, 0, l245, 4u32, l237)?;
                            ops::i64_store(vm, 0, l245, 8u32, l238)?;
                            ops::i32_store(vm, 0, l245, 16u32, l244)?;
                            l246 = l245;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(l246);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            'blk_32: {
                if ops::i64_eq(l66, 0i64) != 0 {
                    l247 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l248 = s_i32_0;
                    ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
                    ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
                    l249 = l248;
                    l250 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l251 = s_i32_0;
                    ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                    ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l252 = s_i32_1;
                    ops::i32_store(vm, 0, l252, 0u32, ops::i32_add(l252, 16i32))?;
                    ops::i32_store(vm, 0, l252, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l252, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l252, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l252, 16u32, 7957695015293251408i64)?;
                    ops::i64_store(vm, 0, l252, 24u32, 8462954687709080673i64)?;
                    ops::i32_store8(vm, 0, l252, 32u32, 99i32)?;
                    ops::i32_store8(vm, 0, l252, 33u32, 116i32)?;
                    ops::i32_store8(vm, 0, l252, 34u32, 32i32)?;
                    l253 = l252;
                    l254 = l53;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l255 = s_i32_1;
                    ops::i32_store(vm, 0, l255, 0u32, ops::i32_add(l255, 16i32))?;
                    ops::i32_store(vm, 0, l255, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l255, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l255, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l255, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l255, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l255, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l255, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l255, 20u32, 32i32)?;
                    l256 = l255;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
                    l257 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
                    l258 = s_i32_1;
                    ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
                    ops::i32_store(vm, 0, l258, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l258, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l258, 16u32, 7306000180027157792i64)?;
                    ops::i64_store(vm, 0, l258, 24u32, 8386019601223347299i64)?;
                    ops::i64_store(vm, 0, l258, 32u32, 8007528176368839712i64)?;
                    ops::i64_store(vm, 0, l258, 40u32, 2338616618090784110i64)?;
                    ops::i32_store8(vm, 0, l258, 48u32, 116i32)?;
                    ops::i32_store8(vm, 0, l258, 49u32, 121i32)?;
                    ops::i32_store8(vm, 0, l258, 50u32, 112i32)?;
                    ops::i32_store8(vm, 0, l258, 51u32, 101i32)?;
                    l259 = l258;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l260 = s_i32_1;
                    ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
                    ops::i32_store(vm, 0, l260, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l260, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l260, 16u32, l253)?;
                    ops::i32_store(vm, 0, l260, 20u32, l254)?;
                    ops::i32_store(vm, 0, l260, 24u32, l256)?;
                    ops::i32_store(vm, 0, l260, 28u32, l257)?;
                    ops::i32_store(vm, 0, l260, 32u32, l259)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l251, l260, host)?;
                    l261 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l262 = s_i32_0;
                    ops::i32_store8(vm, 0, l262, 0u32, l247)?;
                    ops::i32_store(vm, 0, l262, 4u32, l249)?;
                    ops::i64_store(vm, 0, l262, 8u32, l250)?;
                    ops::i32_store(vm, 0, l262, 16u32, l261)?;
                    l263 = l262;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l263);
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l65, host)?;
    l264 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l264, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_1), 10i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
    l265 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l265, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l265, s_i32_1, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l265, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l3, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l265, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l53, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l265, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l265, l264, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l265, s_i32_1, host)?;
    l266 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l265, host)?;
    l267 = s_i32_0;
    l268 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l269 = s_i32_0;
    ops::i32_store(vm, 0, l269, 0u32, ops::i32_add(l269, 16i32))?;
    ops::i32_store(vm, 0, l269, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l269, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l269, 12u32, 1i32)?;
    l270 = l269;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l271 = s_i32_0;
    ops::i32_store8(vm, 0, l271, 0u32, l266)?;
    ops::i32_store(vm, 0, l271, 4u32, l267)?;
    ops::i64_store(vm, 0, l271, 8u32, l268)?;
    ops::i32_store(vm, 0, l271, 16u32, l270)?;
    l272 = l271;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l272);
    }

    #[inline(never)]
    pub fn f_09ad2beefbfe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 29i32, host)?;
    l47 = s_i32_2;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l0, l9, l47, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l54 = s_i32_0;
            vm.memory_copy(0, 0, l54, l52, 28i32, host)?;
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l61 = s_i32_1;
    vm.memory_copy(0, 0, l61, l59, 28i32, host)?;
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 24u32)?;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l72 = s_i32_0;
                    vm.memory_copy(0, 0, l72, l70, 28i32, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l79 = s_i32_0;
            vm.memory_copy(0, 0, l79, l77, 28i32, host)?;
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
    pub fn f_cc5e4a6b9d94_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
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
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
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
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l62 = s_i32_1;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l62, 16u32, 8295758535559373123i64)?;
                            ops::i32_store8(vm, 0, l62, 24u32, 112i32)?;
                            ops::i32_store8(vm, 0, l62, 25u32, 101i32)?;
                            ops::i32_store8(vm, 0, l62, 26u32, 99i32)?;
                            ops::i32_store8(vm, 0, l62, 27u32, 105i32)?;
                            ops::i32_store8(vm, 0, l62, 28u32, 102i32)?;
                            ops::i32_store8(vm, 0, l62, 29u32, 121i32)?;
                            ops::i32_store8(vm, 0, l62, 30u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l63 = s_i32_2;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 2322211578007809890i64)?;
                            ops::i32_store8(vm, 0, l63, 24u32, 64i32)?;
                            ops::i32_store8(vm, 0, l63, 25u32, 100i32)?;
                            ops::i32_store8(vm, 0, l63, 26u32, 99i32)?;
                            ops::i32_store8(vm, 0, l63, 27u32, 39i32)?;
                            ops::i32_store8(vm, 0, l63, 28u32, 32i32)?;
                            ops::i32_store8(vm, 0, l63, 29u32, 100i32)?;
                            ops::i32_store8(vm, 0, l63, 30u32, 105i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l62, l63, host)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l64 = s_i32_2;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l64, 16u32, 2334402177157784946i64)?;
                            ops::i32_store8(vm, 0, l64, 24u32, 97i32)?;
                            ops::i32_store8(vm, 0, l64, 25u32, 110i32)?;
                            ops::i32_store8(vm, 0, l64, 26u32, 100i32)?;
                            ops::i32_store8(vm, 0, l64, 27u32, 32i32)?;
                            ops::i32_store8(vm, 0, l64, 28u32, 105i32)?;
                            ops::i32_store8(vm, 0, l64, 29u32, 110i32)?;
                            ops::i32_store8(vm, 0, l64, 30u32, 108i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                            l65 = s_i32_3;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 9i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 9i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l65, 16u32, 7094700101341638249i64)?;
                            ops::i32_store8(vm, 0, l65, 24u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l64, l65, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_1, s_i32_2, host)?;
                            l66 = s_i32_1;
                            l67 = l35;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                            l68 = s_i32_1;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l68, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l68, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l68, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l68, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l68, 20u32, 32i32)?;
                            l69 = l68;
                            s_i64_1 = ops::i64_load(vm, 0, l22, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l22, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
                            l70 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l71 = s_i32_1;
                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                            ops::i32_store(vm, 0, l71, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l71, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l71, 16u32, l66)?;
                            ops::i32_store(vm, 0, l71, 20u32, l67)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l71, 24u32, l69)?;
                            ops::i32_store(vm, 0, l71, 28u32, l70)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l61, l71, host)?;
                            l72 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store8(vm, 0, l73, 0u32, l57)?;
                            ops::i32_store(vm, 0, l73, 4u32, l59)?;
                            ops::i32_store(vm, 0, l73, 8u32, l60)?;
                            ops::i32_store(vm, 0, l73, 12u32, l72)?;
                            l74 = l73;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l74));
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l54, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                    vm.deduct_1(host)?;
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l76 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            l78 = l77;
                            l79 = l1;
                            s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                            l80 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l76)?;
                            ops::i32_store(vm, 0, l81, 4u32, l78)?;
                            ops::i32_store(vm, 0, l81, 8u32, l79)?;
                            ops::i32_store(vm, 0, l81, 12u32, l80)?;
                            l82 = l81;
                            vm.set_mapped_i32(g_map, 0usize, l8)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
                        } else {
                        }
                    }
                    l49 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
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
            l83 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            l85 = l84;
            l86 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l88 = s_i32_1;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l88, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l88, 24u32, 7021781887175975968i64)?;
            ops::i64_store(vm, 0, l88, 32u32, 8387498147943770484i64)?;
            ops::i64_store(vm, 0, l88, 40u32, 2837959839750058597i64)?;
            ops::i32_store8(vm, 0, l88, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l88, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l88, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l88, 51u32, 32i32)?;
            l89 = l88;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            l90 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l91 = s_i32_1;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l91, 16u32, l89)?;
            ops::i32_store(vm, 0, l91, 20u32, l90)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l87, l91, host)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store8(vm, 0, l93, 0u32, l83)?;
            ops::i32_store(vm, 0, l93, 4u32, l85)?;
            ops::i32_store(vm, 0, l93, 8u32, l86)?;
            ops::i32_store(vm, 0, l93, 12u32, l92)?;
            l94 = l93;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l94));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l51, host)?;
    l95 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l96 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            l99 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l101 = s_i32_1;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l101, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l101, 24u32, 7021781887175975968i64)?;
            ops::i64_store(vm, 0, l101, 32u32, 8387498147943770484i64)?;
            ops::i64_store(vm, 0, l101, 40u32, 2837959839750058597i64)?;
            ops::i32_store8(vm, 0, l101, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l101, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l101, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l101, 51u32, 32i32)?;
            l102 = l101;
            s_i64_1 = ops::i64_load(vm, 0, l95, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l95, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l103 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l104 = s_i32_1;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 16u32, l102)?;
            ops::i32_store(vm, 0, l104, 20u32, l103)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l100, l104, host)?;
            l105 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store8(vm, 0, l106, 0u32, l96)?;
            ops::i32_store(vm, 0, l106, 4u32, l98)?;
            ops::i32_store(vm, 0, l106, 8u32, l99)?;
            ops::i32_store(vm, 0, l106, 12u32, l105)?;
            l107 = l106;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l107));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    l108 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l109 = s_i32_1;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l109, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l109, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l109, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l109, 19u32, 110i32)?;
    ops::i32_store8(vm, 0, l109, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l108, l109, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l110, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l110, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l110, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l108, l110, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l111 = s_i32_1;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l111, 16u32, 101i32)?;
                    ops::i32_store8(vm, 0, l111, 17u32, 110i32)?;
                    ops::i32_store8(vm, 0, l111, 18u32, 117i32)?;
                    ops::i32_store8(vm, 0, l111, 19u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l108, l111, host)?;
                }
            }
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l112 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l113 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            l114 = l113;
            l115 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l117 = s_i32_1;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l117, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l117, 17u32, 112i32)?;
            ops::i32_store8(vm, 0, l117, 18u32, 117i32)?;
            ops::i32_store8(vm, 0, l117, 19u32, 98i32)?;
            ops::i32_store8(vm, 0, l117, 20u32, 32i32)?;
            l118 = l117;
            l119 = l108;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l120 = s_i32_1;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l120, 16u32, 8241987967223341095i64)?;
            ops::i64_store(vm, 0, l120, 24u32, 8386019639828247649i64)?;
            ops::i32_store8(vm, 0, l120, 32u32, 32i32)?;
            l121 = l120;
            s_i64_1 = ops::i64_load(vm, 0, l95, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l95, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l122 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l123 = s_i32_1;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l123, 16u32, 8315736661801919008i64)?;
            ops::i64_store(vm, 0, l123, 24u32, 7449363159022793760i64)?;
            ops::i64_store(vm, 0, l123, 32u32, 8299615282052223589i64)?;
            ops::i32_store8(vm, 0, l123, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l123, 41u32, 51i32)?;
            ops::i32_store8(vm, 0, l123, 42u32, 41i32)?;
            l124 = l123;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l125 = s_i32_1;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l125, 16u32, l118)?;
            ops::i32_store(vm, 0, l125, 20u32, l119)?;
            ops::i32_store(vm, 0, l125, 24u32, l121)?;
            ops::i32_store(vm, 0, l125, 28u32, l122)?;
            ops::i32_store(vm, 0, l125, 32u32, l124)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l116, l125, host)?;
            l126 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store8(vm, 0, l127, 0u32, l112)?;
            ops::i32_store(vm, 0, l127, 4u32, l114)?;
            ops::i32_store(vm, 0, l127, 8u32, l115)?;
            ops::i32_store(vm, 0, l127, 12u32, l126)?;
            l128 = l127;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l128));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l129 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l129, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l129, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l129, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l129, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l129, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l129, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l108, l129, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l51, 1i32, l49, l50, l5, l3, l4, host)?;
            l130 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l130, 0u32)?;
            l131 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
            l132 = s_i32_0;
            l133 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l130, 8u32)?;
            l134 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l135 = s_i32_0;
            vm.memory_copy(0, 0, l135, l133, 28i32, host)?;
            ops::i64_store(vm, 0, l135, 0u32, l134)?;
            l136 = l135;
            s_i32_0 = ops::i32_load(vm, 0, l130, 16u32)?;
            l137 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store8(vm, 0, l138, 0u32, l131)?;
            ops::i32_store(vm, 0, l138, 4u32, l132)?;
            ops::i32_store(vm, 0, l138, 8u32, l136)?;
            ops::i32_store(vm, 0, l138, 12u32, l137)?;
            l139 = l138;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l139));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l140 = s_i32_1;
    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
    ops::i32_store(vm, 0, l140, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l140, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l140, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l140, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l108, l140, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l141 = l0;
            l142 = l1;
            l143 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l144 = s_i32_0;
            vm.memory_copy(0, 0, l144, l142, 28i32, host)?;
            ops::i64_store(vm, 0, l144, 0u32, l143)?;
            l145 = l144;
            l146 = 1i32;
            l147 = l49;
            l148 = l50;
            l149 = l5;
            l150 = l4;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            let __t0 = l141;
            let __t1 = l145;
            let __t2 = l146;
            let __t3 = l147;
            let __t4 = l148;
            let __t5 = l149;
            let __t6 = l150;
            return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6);
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
    l151 = s_i32_2;
    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
    ops::i32_store(vm, 0, l151, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l151, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l151, 16u32, 8081463732040132193i64)?;
    ops::i32_store8(vm, 0, l151, 24u32, 117i32)?;
    ops::i32_store8(vm, 0, l151, 25u32, 98i32)?;
    ops::i32_store8(vm, 0, l151, 26u32, 39i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l0, l51, l151, host)?;
    l152 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l153 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l154 = s_i32_0;
            ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
            ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
            l155 = l154;
            l156 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l152, 32u32)?;
            l157 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l158 = s_i32_0;
            vm.memory_copy(0, 0, l158, l156, 28i32, host)?;
            ops::i64_store(vm, 0, l158, 0u32, l157)?;
            l159 = l158;
            s_i32_0 = ops::i32_load(vm, 0, l152, 40u32)?;
            l160 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l161 = s_i32_0;
            ops::i32_store8(vm, 0, l161, 0u32, l153)?;
            ops::i32_store(vm, 0, l161, 4u32, l155)?;
            ops::i32_store(vm, 0, l161, 8u32, l159)?;
            ops::i32_store(vm, 0, l161, 12u32, l160)?;
            l162 = l161;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l162));
        } else {
        }
    }
    l163 = l1;
    s_i64_1 = ops::i64_load(vm, 0, l152, 32u32)?;
    l164 = s_i64_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l165 = s_i32_1;
    vm.memory_copy(0, 0, l165, l163, 28i32, host)?;
    ops::i64_store(vm, 0, l165, 0u32, l164)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l0, l165, 0i32, host)?;
    l166 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l166, 0u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l167 = l166;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l167));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l166, 8u32)?;
    l168 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l168, 24u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l168, 0u32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l169 = s_i32_2;
            ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
            ops::i32_store(vm, 0, l169, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l169, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l169, 16u32, 8081463732040132193i64)?;
            ops::i64_store(vm, 0, l169, 24u32, 8317708033331782261i64)?;
            ops::i64_store(vm, 0, l169, 32u32, 7162240872957763956i64)?;
            ops::i64_store(vm, 0, l169, 40u32, 7957695015158964588i64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l0, s_i64_1, l169, host)?;
            l170 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l171 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    l173 = l172;
                    l174 = l168;
                    s_i64_0 = ops::i64_load(vm, 0, l170, 24u32)?;
                    l175 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l176 = s_i32_0;
                    vm.memory_copy(0, 0, l176, l174, 28i32, host)?;
                    ops::i64_store(vm, 0, l176, 0u32, l175)?;
                    l177 = l176;
                    s_i32_0 = ops::i32_load(vm, 0, l170, 32u32)?;
                    l178 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l179 = s_i32_0;
                    ops::i32_store8(vm, 0, l179, 0u32, l171)?;
                    ops::i32_store(vm, 0, l179, 4u32, l173)?;
                    ops::i32_store(vm, 0, l179, 8u32, l177)?;
                    ops::i32_store(vm, 0, l179, 12u32, l178)?;
                    l180 = l179;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l180));
                } else {
                }
            }
            l181 = l168;
            s_i64_0 = ops::i64_load(vm, 0, l170, 24u32)?;
            l182 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l183 = s_i32_0;
            vm.memory_copy(0, 0, l183, l181, 28i32, host)?;
            ops::i64_store(vm, 0, l183, 0u32, l182)?;
            l168 = l183;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l166, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_1), 12i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, s_i64_0, host)?;
    l184 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l184, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l184, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l49, l50, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l184, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l152, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l184, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l152, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l184, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l166, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l184, s_i32_1, host)?;
    l185 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l184, host)?;
    l186 = s_i32_0;
    l187 = l168;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l188 = s_i32_0;
    ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
    ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
    l189 = l188;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l190 = s_i32_0;
    ops::i32_store8(vm, 0, l190, 0u32, l185)?;
    ops::i32_store(vm, 0, l190, 4u32, l186)?;
    ops::i32_store(vm, 0, l190, 8u32, l187)?;
    ops::i32_store(vm, 0, l190, 12u32, l189)?;
    l191 = l190;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l191));
    }

    #[inline(never)]
    pub fn f_cc5e4a6b9d94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cc5e4a6b9d94_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a80c88a3f6fd_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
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
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l23, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l23, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l23, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l23, 19u32, 110i32)?;
    ops::i32_store8(vm, 0, l23, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l23, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l24, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l24, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l24, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l24, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l24, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l25, 16u32, 101i32)?;
                    ops::i32_store8(vm, 0, l25, 17u32, 110i32)?;
                    ops::i32_store8(vm, 0, l25, 18u32, 117i32)?;
                    ops::i32_store8(vm, 0, l25, 19u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l25, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            l29 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l31, 16u32, 39i32)?;
            l32 = l31;
            l33 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 33i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 8241987967223341095i64)?;
            ops::i64_store(vm, 0, l34, 24u32, 8386019639828247649i64)?;
            ops::i32_store8(vm, 0, l34, 32u32, 32i32)?;
            l35 = l34;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l36 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l37, 16u32, 8315736661801919008i64)?;
            ops::i64_store(vm, 0, l37, 24u32, 7449363159022793760i64)?;
            ops::i64_store(vm, 0, l37, 32u32, 8299615282052223589i64)?;
            ops::i32_store8(vm, 0, l37, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l37, 41u32, 51i32)?;
            ops::i32_store8(vm, 0, l37, 42u32, 41i32)?;
            l38 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l39, 16u32, l32)?;
            ops::i32_store(vm, 0, l39, 20u32, l33)?;
            ops::i32_store(vm, 0, l39, 24u32, l35)?;
            ops::i32_store(vm, 0, l39, 28u32, l36)?;
            ops::i32_store(vm, 0, l39, 32u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l30, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l26)?;
            ops::i32_store(vm, 0, l41, 4u32, l28)?;
            ops::i32_store(vm, 0, l41, 8u32, l29)?;
            ops::i32_store(vm, 0, l41, 12u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l43, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l43, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i64_i64_ret_i32(vm, c_map, 7usize, l0, l6, 0i32, l3, l4, l2, l8, l9, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            l46 = s_i32_0;
            l47 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
            l48 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l49 = s_i32_0;
            vm.memory_copy(0, 0, l49, l47, 28i32, host)?;
            ops::i64_store(vm, 0, l49, 0u32, l48)?;
            l50 = l49;
            s_i32_0 = ops::i32_load(vm, 0, l44, 16u32)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l45)?;
            ops::i32_store(vm, 0, l52, 4u32, l46)?;
            ops::i32_store(vm, 0, l52, 8u32, l50)?;
            ops::i32_store(vm, 0, l52, 12u32, l51)?;
            l53 = l52;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l54 = s_i32_1;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l54, 17u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l54, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l55 = s_i32_1;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l55, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l55, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l55, 18u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l55, host)?;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            l59 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l61 = s_i32_1;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l61, 16u32, 39i32)?;
            l62 = l61;
            l63 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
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
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l66 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
            l67 = s_i32_1;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l67, 16u32, 8246126602240748832i64)?;
            ops::i64_store(vm, 0, l67, 24u32, 7809558848685302629i64)?;
            ops::i64_store(vm, 0, l67, 32u32, 8241987967223341164i64)?;
            ops::i32_store8(vm, 0, l67, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l67, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l67, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l67, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l67, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l67, 45u32, 115i32)?;
            l68 = l67;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l69 = s_i32_1;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 5i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l69, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l62)?;
            ops::i32_store(vm, 0, l69, 20u32, l63)?;
            ops::i32_store(vm, 0, l69, 24u32, l65)?;
            ops::i32_store(vm, 0, l69, 28u32, l66)?;
            ops::i32_store(vm, 0, l69, 32u32, l68)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l60, l69, host)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l56)?;
            ops::i32_store(vm, 0, l71, 4u32, l58)?;
            ops::i32_store(vm, 0, l71, 8u32, l59)?;
            ops::i32_store(vm, 0, l71, 12u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l73 = s_i32_1;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l73, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l73, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l73, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l73, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l74, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l74, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l74, 18u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l74, host)?;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            l75 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            l78 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l80 = s_i32_1;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l80, 16u32, 39i32)?;
            l81 = l80;
            l82 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l83, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l83, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l83, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l83, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l83, 20u32, 32i32)?;
            l84 = l83;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l85 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
            l86 = s_i32_1;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l86, 16u32, 7017575154564950304i64)?;
            ops::i64_store(vm, 0, l86, 24u32, 3272818884425690476i64)?;
            ops::i64_store(vm, 0, l86, 32u32, 7236828443334962799i64)?;
            ops::i32_store8(vm, 0, l86, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l86, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l86, 42u32, 105i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
            l87 = s_i32_2;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l87, 16u32, 7234319696884687219i64)?;
            ops::i64_store(vm, 0, l87, 24u32, 8459008514595250464i64)?;
            ops::i64_store(vm, 0, l87, 32u32, 7791350979342919020i64)?;
            ops::i32_store8(vm, 0, l87, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l87, 41u32, 118i32)?;
            ops::i32_store8(vm, 0, l87, 42u32, 101i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l88 = s_i32_3;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l88, 16u32, 108i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l87, l88, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l86, s_i32_2, host)?;
            l89 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l90 = s_i32_1;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l90, 16u32, l81)?;
            ops::i32_store(vm, 0, l90, 20u32, l82)?;
            ops::i32_store(vm, 0, l90, 24u32, l84)?;
            ops::i32_store(vm, 0, l90, 28u32, l85)?;
            ops::i32_store(vm, 0, l90, 32u32, l89)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l90, host)?;
            l91 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store8(vm, 0, l92, 0u32, l75)?;
            ops::i32_store(vm, 0, l92, 4u32, l77)?;
            ops::i32_store(vm, 0, l92, 8u32, l78)?;
            ops::i32_store(vm, 0, l92, 12u32, l91)?;
            l93 = l92;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l93));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l94 = s_i32_1;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l94, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l94, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l94, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l94, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l94, 20u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l94, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l95 = l0;
            l96 = l1;
            l97 = l6;
            l98 = l8;
            l99 = l9;
            l100 = l2;
            l101 = l3;
            l102 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t0 = l95;
            let __t1 = l96;
            let __t2 = l97;
            let __t3 = l98;
            let __t4 = l99;
            let __t5 = l100;
            let __t6 = l101;
            let __t7 = l102;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(c_map, 9usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l103 = s_i32_1;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l103, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l103, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l103, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l103, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l104 = l0;
            l105 = l1;
            l106 = l6;
            l107 = l8;
            vm.deduct_1(host)?;
            l108 = l9;
            l109 = l2;
            l110 = l3;
            l111 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t8 = l104;
            let __t9 = l105;
            let __t10 = l106;
            let __t11 = l107;
            let __t12 = l108;
            let __t13 = l109;
            let __t14 = l110;
            let __t15 = l111;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_i32_i32_ret_i32(c_map, 10usize, __t8, __t9, __t10, __t11, __t12, __t13, __t14, __t15);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l112 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l112, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l112, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l22, l112, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l113 = l0;
            l114 = l1;
            l115 = 0i32;
            l116 = l3;
            l117 = l4;
            l118 = l2;
            l119 = l9;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t16 = l113;
            let __t17 = l114;
            let __t18 = l115;
            let __t19 = l116;
            let __t20 = l117;
            let __t21 = l118;
            let __t22 = l119;
            return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i64_ret_i32(c_map, 12usize, __t16, __t17, __t18, __t19, __t20, __t21, __t22);
        } else {
        }
    }
    l120 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l121 = s_i32_0;
    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
    ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
    l122 = l121;
    l123 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l124 = s_i32_0;
    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
    ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l125 = s_i32_1;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 28i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 28i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l125, 16u32, 8386658464824651349i64)?;
    ops::i64_store(vm, 0, l125, 24u32, 7795010154040157285i64)?;
    ops::i64_store(vm, 0, l125, 32u32, 7741533967079536229i64)?;
    ops::i32_store8(vm, 0, l125, 40u32, 101i32)?;
    ops::i32_store8(vm, 0, l125, 41u32, 110i32)?;
    ops::i32_store8(vm, 0, l125, 42u32, 32i32)?;
    ops::i32_store8(vm, 0, l125, 43u32, 39i32)?;
    l126 = l125;
    l127 = l22;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l128 = s_i32_1;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l128, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l128, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l128, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l128, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l128, 20u32, 32i32)?;
    l129 = l128;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
    l130 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l131 = s_i32_1;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l131, 16u32, l126)?;
    ops::i32_store(vm, 0, l131, 20u32, l127)?;
    ops::i32_store(vm, 0, l131, 24u32, l129)?;
    ops::i32_store(vm, 0, l131, 28u32, l130)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l124, l131, host)?;
    l132 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l133 = s_i32_0;
    ops::i32_store8(vm, 0, l133, 0u32, l120)?;
    ops::i32_store(vm, 0, l133, 4u32, l122)?;
    ops::i32_store(vm, 0, l133, 8u32, l123)?;
    ops::i32_store(vm, 0, l133, 12u32, l132)?;
    l134 = l133;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l134));
    }

    #[inline(never)]
    pub fn f_a80c88a3f6fd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a80c88a3f6fd_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_be9e0967a324(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, 0i64, 1i32, host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, l3, 24u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l10 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, s_i32_1, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l12 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
    l13 = s_i64_0;
    l14 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 16u32, l16)?;
    l15 = l17;
    l18 = 0i32;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l13, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l13, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l19, 16u32, 110i32)?;
                    ops::i32_store8(vm, 0, l19, 17u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l19, host)?;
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l13, host)?;
            l20 = s_i32_0;
            'blk_5: {
                if l11 != 0 {
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l25, 16u32, 2316929815529142823i64)?;
                    ops::i64_store(vm, 0, l25, 24u32, 8532478939282696548i64)?;
                    ops::i32_store8(vm, 0, l25, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l25, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l25, 34u32, 99i32)?;
                    ops::i32_store8(vm, 0, l25, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l25, 36u32, 110i32)?;
                    ops::i32_store8(vm, 0, l25, 37u32, 110i32)?;
                    ops::i32_store8(vm, 0, l25, 38u32, 111i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l26 = s_i32_2;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l26, 16u32, 7234297663803367540i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l26, 24u32, 7214809979770314853i64)?;
                    ops::i32_store8(vm, 0, l26, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l26, 33u32, 99i32)?;
                    ops::i32_store8(vm, 0, l26, 34u32, 108i32)?;
                    ops::i32_store8(vm, 0, l26, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l26, 36u32, 114i32)?;
                    ops::i32_store8(vm, 0, l26, 37u32, 97i32)?;
                    ops::i32_store8(vm, 0, l26, 38u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
                    l27 = s_i32_3;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l27, 16u32, 105i32)?;
                    ops::i32_store8(vm, 0, l27, 17u32, 111i32)?;
                    ops::i32_store8(vm, 0, l27, 18u32, 110i32)?;
                    ops::i32_store8(vm, 0, l27, 19u32, 32i32)?;
                    ops::i32_store8(vm, 0, l27, 20u32, 97i32)?;
                    ops::i32_store8(vm, 0, l27, 21u32, 116i32)?;
                    ops::i32_store8(vm, 0, l27, 22u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l26, l27, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, s_i32_2, host)?;
                    l28 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l20, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l20, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l29 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l30, 16u32, l28)?;
                    ops::i32_store(vm, 0, l30, 20u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, l30, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l21)?;
                    ops::i32_store(vm, 0, l32, 4u32, l23)?;
                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l33);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l13, 1i64, host)?;
            l34 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l34, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l39 = s_i32_1;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 7377213297610813472i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 2842736904128062836i64)?;
                    ops::i32_store8(vm, 0, l39, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l39, 41u32, 97i32)?;
                    ops::i32_store8(vm, 0, l39, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l39, 43u32, 32i32)?;
                    l40 = l39;
                    s_i64_1 = ops::i64_load(vm, 0, l20, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l20, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l41 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l42 = s_i32_1;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l42, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l42, 16u32, l40)?;
                    ops::i32_store(vm, 0, l42, 20u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l38, l42, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store8(vm, 0, l44, 0u32, l35)?;
                    ops::i32_store(vm, 0, l44, 4u32, l37)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l34, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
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
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 54i32, host)?;
                    l51 = s_i32_1;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l51, 24u32, 7021238698534596128i64)?;
                    ops::i64_store(vm, 0, l51, 32u32, 2335244368633423203i64)?;
                    ops::i64_store(vm, 0, l51, 40u32, 7937348543964276321i64)?;
                    ops::i32_store8(vm, 0, l51, 48u32, 115i32)?;
                    ops::i32_store8(vm, 0, l51, 49u32, 39i32)?;
                    ops::i32_store8(vm, 0, l51, 50u32, 32i32)?;
                    ops::i32_store8(vm, 0, l51, 51u32, 97i32)?;
                    ops::i32_store8(vm, 0, l51, 52u32, 116i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l51, 53u32, 32i32)?;
                    l52 = l51;
                    s_i64_1 = ops::i64_load(vm, 0, l46, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l46, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l53 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l54, 16u32, l52)?;
                    ops::i32_store(vm, 0, l54, 20u32, l53)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l50, l54, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l47)?;
                    ops::i32_store(vm, 0, l56, 4u32, l49)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l57);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l46, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l46, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, s_i32_0, s_i64_1, s_i64_2, host)?;
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                    l62 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l59)?;
                    ops::i32_store(vm, 0, l63, 4u32, l61)?;
                    ops::i32_store(vm, 0, l63, 8u32, l62)?;
                    l64 = l63;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l64);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l65, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l66 = s_i32_1;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l66, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l66, 17u32, 116i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l66, 18u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l66, host)?;
            l18 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l34, 1i64, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 38i32, host)?;
            l67 = s_i32_2;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l67, 16u32, 7937348543964276321i64)?;
            ops::i64_store(vm, 0, l67, 24u32, 7020095206286436211i64)?;
            ops::i32_store8(vm, 0, l67, 32u32, 114i32)?;
            ops::i32_store8(vm, 0, l67, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l67, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l67, 35u32, 105i32)?;
            ops::i32_store8(vm, 0, l67, 36u32, 111i32)?;
            ops::i32_store8(vm, 0, l67, 37u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l0, s_i64_1, l67, host)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 32u32)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l69)?;
                    ops::i32_store(vm, 0, l73, 4u32, l71)?;
                    ops::i32_store(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l74);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l68, 24u32)?;
            l13 = s_i64_0;
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 16u32, l75)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l65, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l76, s_i32_1, host)?;
            l15 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
    l77 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l78 = s_i32_0;
    l79 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l80 = l81;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_10;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, l13, 0i64, 1i32, host)?;
            l82 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l83 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    l85 = l84;
                    s_i32_0 = ops::i32_load(vm, 0, l82, 24u32)?;
                    l86 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l83)?;
                    ops::i32_store(vm, 0, l87, 4u32, l85)?;
                    ops::i32_store(vm, 0, l87, 8u32, l86)?;
                    l88 = l87;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l88);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l82, 8u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    'blk_14: {
                        if l11 != 0 {
                            l89 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                            l91 = l90;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                            ops::i32_store(vm, 0, l92, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l92, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l92, 16u32, 8386093285582599492i64)?;
                            ops::i64_store(vm, 0, l92, 24u32, 7161919814584705125i64)?;
                            ops::i64_store(vm, 0, l92, 32u32, 8386658473162842151i64)?;
                            ops::i32_store8(vm, 0, l92, 40u32, 105i32)?;
                            ops::i32_store8(vm, 0, l92, 41u32, 118i32)?;
                            ops::i32_store8(vm, 0, l92, 42u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l93 = s_i32_1;
                            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                            ops::i32_store(vm, 0, l93, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l93, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l93, 16u32, 2334397804646326816i64)?;
                            ops::i64_store(vm, 0, l93, 24u32, 8386109743896421732i64)?;
                            ops::i32_store8(vm, 0, l93, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l93, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l93, 34u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l92, l93, host)?;
                            l94 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l95 = s_i32_0;
                            ops::i32_store8(vm, 0, l95, 0u32, l89)?;
                            ops::i32_store(vm, 0, l95, 4u32, l91)?;
                            ops::i32_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l96);
                        } else {
                        }
                    }
                    l11 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l82, 12u32)?;
                    l12 = s_i32_0;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l82, 16u32)?;
            l13 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_15: {
                if ops::i64_ge_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, s_i32_1, host)?;
                    break 'blk_10;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l13, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
                    l98 = s_i32_1;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l98, 16u32, 117i32)?;
                    ops::i32_store8(vm, 0, l98, 17u32, 115i32)?;
                    ops::i32_store8(vm, 0, l98, 18u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l98, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    'blk_18: {
                        if l11 != 0 {
                            l99 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l103 = s_i32_1;
                            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                            ops::i32_store(vm, 0, l103, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l103, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l103, 16u32, 2316929815529142823i64)?;
                            ops::i64_store(vm, 0, l103, 24u32, 8532478939282696548i64)?;
                            ops::i32_store8(vm, 0, l103, 32u32, 101i32)?;
                            ops::i32_store8(vm, 0, l103, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l103, 34u32, 99i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l104 = s_i32_2;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l104, 16u32, 8246126602173181537i64)?;
                            ops::i64_store(vm, 0, l104, 24u32, 8441751646377436005i64)?;
                            ops::i32_store8(vm, 0, l104, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l104, 33u32, 101i32)?;
                            ops::i32_store8(vm, 0, l104, 34u32, 39i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
                            l105 = s_i32_3;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 11i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 11i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l105, 16u32, 2338619929465284896i64)?;
                            ops::i32_store8(vm, 0, l105, 24u32, 97i32)?;
                            ops::i32_store8(vm, 0, l105, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l105, 26u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l104, l105, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l103, s_i32_2, host)?;
                            l106 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l97, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l97, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                            l107 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l108 = s_i32_1;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l108, 16u32, l106)?;
                            ops::i32_store(vm, 0, l108, 20u32, l107)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l102, l108, host)?;
                            l109 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store8(vm, 0, l110, 0u32, l99)?;
                            ops::i32_store(vm, 0, l110, 4u32, l101)?;
                            ops::i32_store(vm, 0, l110, 8u32, l109)?;
                            l111 = l110;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l111);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l82, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 19usize, l0, l13, s_i32_2, host)?;
                    l112 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l113 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                            l115 = l114;
                            s_i32_0 = ops::i32_load(vm, 0, l112, 24u32)?;
                            l116 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store8(vm, 0, l117, 0u32, l113)?;
                            ops::i32_store(vm, 0, l117, 4u32, l115)?;
                            ops::i32_store(vm, 0, l117, 8u32, l116)?;
                            l118 = l117;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l118);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l112, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l77, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l112, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l78, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l79, 1i64, host)?;
                    l79 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l112, 16u32)?;
                    l13 = s_i64_0;
                    vm.deduct_1(host)?;
                    continue 'blk_11;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_20: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_21: {
                        if ops::i64_eq(l79, 0i64) != 0 {
                            s_i32_0 = ops::i32_eqz(l14);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, s_i32_1, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                            l80 = s_i32_0;
                        }
                    }
                } else {
                }
            }
            break 'blk_10;
            break 'blk_11;
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l78, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 21usize, l0, l13, s_i32_2, l18, host)?;
    l119 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l119, 0u32)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l120 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
            l123 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l124 = s_i32_0;
            ops::i32_store8(vm, 0, l124, 0u32, l120)?;
            ops::i32_store(vm, 0, l124, 4u32, l122)?;
            ops::i32_store(vm, 0, l124, 8u32, l123)?;
            l125 = l124;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l125);
        } else {
        }
    }
    l127 = l13;
    s_i32_0 = ops::i32_load(vm, 0, l119, 4u32)?;
    l128 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l129, 16u32, l128)?;
    l130 = l129;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    l132 = l131;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l133 = s_i32_0;
    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
    l134 = l133;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    l136 = l135;
    l137 = 0i32;
    l138 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l139 = s_i32_0;
    ops::i64_store(vm, 0, l139, 0u32, l127)?;
    ops::i32_store(vm, 0, l139, 8u32, l130)?;
    ops::i32_store(vm, 0, l139, 12u32, l132)?;
    ops::i32_store(vm, 0, l139, 16u32, l134)?;
    ops::i32_store(vm, 0, l139, 20u32, l136)?;
    ops::i32_store8(vm, 0, l139, 24u32, l137)?;
    ops::i32_store8(vm, 0, l139, 25u32, l138)?;
    l126 = l139;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 128i64, host)?;
    l140 = s_i32_0;
    'blk_24: {
        'blk_25: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_24;
            }
            s_i64_1 = ops::i64_load(vm, 0, l126, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, s_i64_1, 0i64, 1i32, host)?;
            l141 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l142 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l143 = s_i32_0;
                    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                    ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                    l144 = l143;
                    s_i32_0 = ops::i32_load(vm, 0, l141, 24u32)?;
                    l145 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store8(vm, 0, l146, 0u32, l142)?;
                    ops::i32_store(vm, 0, l146, 4u32, l144)?;
                    ops::i32_store(vm, 0, l146, 8u32, l145)?;
                    l147 = l146;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l147);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_27: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l141, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l80, s_i32_1, host)?;
                    l80 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l141, 8u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    'blk_29: {
                        if l11 != 0 {
                            l148 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l149 = s_i32_0;
                            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                            l150 = l149;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                            l151 = s_i32_0;
                            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                            ops::i32_store(vm, 0, l151, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l151, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l151, 16u32, 8386093285582599492i64)?;
                            ops::i64_store(vm, 0, l151, 24u32, 7161919814584705125i64)?;
                            ops::i64_store(vm, 0, l151, 32u32, 8386658473162842151i64)?;
                            ops::i32_store8(vm, 0, l151, 40u32, 105i32)?;
                            ops::i32_store8(vm, 0, l151, 41u32, 118i32)?;
                            ops::i32_store8(vm, 0, l151, 42u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                            l152 = s_i32_1;
                            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                            ops::i32_store(vm, 0, l152, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l152, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l152, 16u32, 2334397804646326816i64)?;
                            ops::i64_store(vm, 0, l152, 24u32, 8386109743896421732i64)?;
                            ops::i32_store8(vm, 0, l152, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l152, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l152, 34u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l151, l152, host)?;
                            l153 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l154 = s_i32_0;
                            ops::i32_store8(vm, 0, l154, 0u32, l148)?;
                            ops::i32_store(vm, 0, l154, 4u32, l150)?;
                            ops::i32_store(vm, 0, l154, 8u32, l153)?;
                            l155 = l154;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l155);
                        } else {
                        }
                    }
                    l11 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l141, 12u32)?;
                    l12 = s_i32_0;
                } else {
                }
            }
            l156 = l126;
            s_i64_0 = ops::i64_load(vm, 0, l141, 16u32)?;
            l157 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l158 = s_i32_0;
            vm.memory_copy(0, 0, l158, l156, 28i32, host)?;
            ops::i64_store(vm, 0, l158, 0u32, l157)?;
            l126 = l158;
            s_i64_0 = ops::i64_load(vm, 0, l126, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_30: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    'blk_31: {
                        if l11 != 0 {
                            l159 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l160 = s_i32_0;
                            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                            ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                            l161 = l160;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                            l162 = s_i32_0;
                            ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                            ops::i32_store(vm, 0, l162, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l162, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l162, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l162, 24u32, 2838222416754911008i64)?;
                            ops::i64_store(vm, 0, l162, 32u32, 7598807758643225632i64)?;
                            ops::i32_store8(vm, 0, l162, 40u32, 118i32)?;
                            ops::i32_store8(vm, 0, l162, 41u32, 101i32)?;
                            ops::i32_store8(vm, 0, l162, 42u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 42i32, host)?;
                            l163 = s_i32_1;
                            ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                            ops::i32_store(vm, 0, l163, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l163, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l163, 16u32, 8583938196044280929i64)?;
                            ops::i64_store(vm, 0, l163, 24u32, 7214894650776646761i64)?;
                            ops::i64_store(vm, 0, l163, 32u32, 7598805615169528677i64)?;
                            ops::i32_store8(vm, 0, l163, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l163, 41u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l162, l163, host)?;
                            l164 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l165 = s_i32_0;
                            ops::i32_store8(vm, 0, l165, 0u32, l159)?;
                            ops::i32_store(vm, 0, l165, 4u32, l161)?;
                            ops::i32_store(vm, 0, l165, 8u32, l164)?;
                            l166 = l165;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l166);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l140, l80, host)?;
                    break 'blk_24;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l126, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l167 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l167, 32u32)?;
            'blk_32: {
                if ops::i64_ne(s_i64_0, 1i64) != 0 {
                    l168 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    l170 = l169;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 42i32, host)?;
                    l172 = s_i32_1;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l172, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l172, 24u32, 7954874742192759909i64)?;
                    ops::i64_store(vm, 0, l172, 32u32, 6998715245723410804i64)?;
                    ops::i32_store8(vm, 0, l172, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l172, 41u32, 32i32)?;
                    l173 = l172;
                    s_i64_1 = ops::i64_load(vm, 0, l167, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l167, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, s_i64_1, s_i64_2, host)?;
                    l174 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l175 = s_i32_1;
                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                    ops::i32_store(vm, 0, l175, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l175, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l175, 16u32, 8101821937370490400i64)?;
                    ops::i64_store(vm, 0, l175, 24u32, 7214885786081389613i64)?;
                    ops::i32_store8(vm, 0, l175, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l175, 33u32, 99i32)?;
                    ops::i32_store8(vm, 0, l175, 34u32, 108i32)?;
                    ops::i32_store8(vm, 0, l175, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l175, 36u32, 114i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l175, 37u32, 97i32)?;
                    ops::i32_store8(vm, 0, l175, 38u32, 116i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l176 = s_i32_2;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l176, 16u32, 8104338752470413161i64)?;
                    ops::i64_store(vm, 0, l176, 24u32, 8026294576475300709i64)?;
                    ops::i32_store8(vm, 0, l176, 32u32, 108i32)?;
                    ops::i32_store8(vm, 0, l176, 33u32, 117i32)?;
                    ops::i32_store8(vm, 0, l176, 34u32, 109i32)?;
                    ops::i32_store8(vm, 0, l176, 35u32, 110i32)?;
                    ops::i32_store8(vm, 0, l176, 36u32, 32i32)?;
                    ops::i32_store8(vm, 0, l176, 37u32, 49i32)?;
                    ops::i32_store8(vm, 0, l176, 38u32, 41i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l175, l176, host)?;
                    l177 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l178 = s_i32_1;
                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                    ops::i32_store(vm, 0, l178, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l178, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l178, 16u32, l173)?;
                    ops::i32_store(vm, 0, l178, 20u32, l174)?;
                    ops::i32_store(vm, 0, l178, 24u32, l177)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l171, l178, host)?;
                    l179 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l180 = s_i32_0;
                    ops::i32_store8(vm, 0, l180, 0u32, l168)?;
                    ops::i32_store(vm, 0, l180, 4u32, l170)?;
                    ops::i32_store(vm, 0, l180, 8u32, l179)?;
                    l181 = l180;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l181);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 22usize, l0, l126, l80, l11, l12, host)?;
            l182 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l182, 0u32)?;
            'blk_33: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l183 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l184 = s_i32_0;
                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                    l185 = l184;
                    s_i32_0 = ops::i32_load(vm, 0, l182, 12u32)?;
                    l186 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store8(vm, 0, l187, 0u32, l183)?;
                    ops::i32_store(vm, 0, l187, 4u32, l185)?;
                    ops::i32_store(vm, 0, l187, 8u32, l186)?;
                    l188 = l187;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l188);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l182, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l140, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l182, 8u32)?;
            l126 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l189 = s_i32_0;
            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
            ops::i32_store(vm, 0, l189, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l189, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
            l80 = l189;
            l11 = 0i32;
            l12 = l2;
            continue 'blk_25;
            break 'blk_25;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l10, host)?;
    l190 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l77, host)?;
    l191 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l140, host)?;
    l192 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l190, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1), host)?;
    s_i32_1 = ops::i32_load(vm, 0, l191, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l192, 4u32)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, ops::i64_extend_i32_u(s_i32_2), 4i64, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, ops::i64_extend_i32_u(s_i32_1), s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, s_i64_0, s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l193 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l193, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l193, l190, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l193, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l193, l191, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l193, l192, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l193, s_i32_1, host)?;
    l194 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l193, host)?;
    l195 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l196 = s_i32_0;
    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
    ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
    l197 = l196;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l198 = s_i32_0;
    ops::i32_store8(vm, 0, l198, 0u32, l194)?;
    ops::i32_store(vm, 0, l198, 4u32, l195)?;
    ops::i32_store(vm, 0, l198, 8u32, l197)?;
    l199 = l198;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l199);
    }

    #[inline(never)]
    pub fn f_766a0be9d456_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l9;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_766a0be9d456(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_766a0be9d456_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_eff30b2a55a1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_eq(l0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            'blk_4: {
                                if ops::i32_eq(l0, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    'blk_5: {
                                        if ops::i32_eq(l0, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l0, s_i32_1);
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
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

}
