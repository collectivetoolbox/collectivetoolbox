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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_39df4217c7cc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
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
    let mut l105: i64 = 0i64;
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
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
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
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l14 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7593667274555616609i64)?;
            ops::i32_store8(vm, 0, l22, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l22, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l22, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l22, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l22, 44u32, 103i32)?;
            ops::i32_store8(vm, 0, l22, 45u32, 32i32)?;
            l23 = l22;
            l24 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l25, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l25, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l25, 26u32, 70i32)?;
            l26 = l25;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l23)?;
            ops::i32_store(vm, 0, l27, 20u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l26)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l15)?;
            ops::i32_store(vm, 0, l29, 4u32, l17)?;
            ops::i32_store(vm, 0, l29, 8u32, l19)?;
            ops::i64_store(vm, 0, l29, 16u32, l20)?;
            ops::i32_store(vm, 0, l29, 24u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l14, host)?;
    l31 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l31, 24u32)?;
    l32 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l31, 32u32)?;
    l33 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            l39 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l41 = s_i32_1;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 7593667274555616609i64)?;
            ops::i32_store8(vm, 0, l41, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l41, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l41, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 44u32, 103i32)?;
            ops::i32_store8(vm, 0, l41, 45u32, 32i32)?;
            l42 = l41;
            l43 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l44, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l44, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l44, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l44, 19u32, 32i32)?;
            l45 = l44;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            l46 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 16u32, l42)?;
            ops::i32_store(vm, 0, l47, 20u32, l43)?;
            ops::i32_store(vm, 0, l47, 24u32, l45)?;
            ops::i32_store(vm, 0, l47, 28u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l40, l47, host)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l34)?;
            ops::i32_store(vm, 0, l49, 4u32, l36)?;
            ops::i32_store(vm, 0, l49, 8u32, l38)?;
            ops::i64_store(vm, 0, l49, 16u32, l39)?;
            ops::i32_store(vm, 0, l49, 24u32, l48)?;
            l50 = l49;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l51, 0i32, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l14, l2, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l54 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
                    l59 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 24u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store8(vm, 0, l61, 0u32, l54)?;
                    ops::i32_store(vm, 0, l61, 4u32, l56)?;
                    ops::i32_store(vm, 0, l61, 8u32, l58)?;
                    ops::i64_store(vm, 0, l61, 16u32, l59)?;
                    ops::i32_store(vm, 0, l61, 24u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l62);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l63 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
            l64 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l65 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    l70 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l72 = s_i32_1;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 4207889692075435808i64)?;
                    ops::i32_store8(vm, 0, l72, 32u32, 39i32)?;
                    ops::i32_store8(vm, 0, l72, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l72, 34u32, 105i32)?;
                    ops::i32_store8(vm, 0, l72, 35u32, 109i32)?;
                    ops::i32_store8(vm, 0, l72, 36u32, 109i32)?;
                    ops::i32_store8(vm, 0, l72, 37u32, 101i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l73 = s_i32_2;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 2340020664395721060i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 8463425275436492385i64)?;
                    ops::i32_store8(vm, 0, l73, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l73, 33u32, 108i32)?;
                    ops::i32_store8(vm, 0, l73, 34u32, 101i32)?;
                    ops::i32_store8(vm, 0, l73, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l73, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l73, 37u32, 121i32)?;
                    ops::i32_store8(vm, 0, l73, 38u32, 112i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l74 = s_i32_3;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l74, 16u32, 101i32)?;
                    ops::i32_store8(vm, 0, l74, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l74, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l74, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 20u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l73, l74, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l72, s_i32_2, host)?;
                    l75 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l63, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l63, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l76 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l77 = s_i32_1;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l77, 16u32, l75)?;
                    ops::i32_store(vm, 0, l77, 20u32, l76)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l71, l77, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l65)?;
                    ops::i32_store(vm, 0, l79, 4u32, l67)?;
                    ops::i32_store(vm, 0, l79, 8u32, l69)?;
                    ops::i64_store(vm, 0, l79, 16u32, l70)?;
                    ops::i32_store(vm, 0, l79, 24u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l80);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l64, host)?;
            l81 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l81, 24u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l63, 24u32)?;
            'blk_7: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l63, 40u32)?;
                    'blk_8: {
                        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l85 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    l86 = l85;
                    l87 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l89 = s_i32_1;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l89, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l89, 24u32, 4207889692075435808i64)?;
                    ops::i32_store8(vm, 0, l89, 32u32, 39i32)?;
                    ops::i32_store8(vm, 0, l89, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l89, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l89, 35u32, 116i32)?;
                    ops::i32_store8(vm, 0, l89, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l89, 37u32, 97i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l90 = s_i32_2;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l90, 16u32, 8388366761961285731i64)?;
                    ops::i64_store(vm, 0, l90, 24u32, 7595451752752488552i64)?;
                    ops::i32_store8(vm, 0, l90, 32u32, 116i32)?;
                    ops::i32_store8(vm, 0, l90, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l90, 34u32, 115i32)?;
                    ops::i32_store8(vm, 0, l90, 35u32, 112i32)?;
                    ops::i32_store8(vm, 0, l90, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l90, 37u32, 99i32)?;
                    ops::i32_store8(vm, 0, l90, 38u32, 101i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
                    l91 = s_i32_3;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l91, 16u32, 8367813887724511520i64)?;
                    ops::i64_store(vm, 0, l91, 24u32, 8104636686919299189i64)?;
                    ops::i32_store8(vm, 0, l91, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l91, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l91, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l91, 35u32, 116i32)?;
                    ops::i32_store8(vm, 0, l91, 36u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l90, l91, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l89, s_i32_2, host)?;
                    l92 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l63, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l63, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l93 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l94 = s_i32_1;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l94, 16u32, l92)?;
                    ops::i32_store(vm, 0, l94, 20u32, l93)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l88, l94, host)?;
                    l95 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store8(vm, 0, l96, 0u32, l82)?;
                    ops::i32_store(vm, 0, l96, 4u32, l84)?;
                    ops::i32_store(vm, 0, l96, 8u32, l86)?;
                    ops::i64_store(vm, 0, l96, 16u32, l87)?;
                    ops::i32_store(vm, 0, l96, 24u32, l95)?;
                    l97 = l96;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l97);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l98 = s_i32_1;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l98, 16u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l98, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
            vm.deduct_1(host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l100 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    l105 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
                    l107 = s_i32_1;
                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                    ops::i32_store(vm, 0, l107, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l107, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l107, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l107, 24u32, 4207889692075435808i64)?;
                    ops::i64_store(vm, 0, l107, 32u32, 2338042707166961703i64)?;
                    ops::i64_store(vm, 0, l107, 40u32, 8751655595870811508i64)?;
                    ops::i32_store8(vm, 0, l107, 48u32, 112i32)?;
                    ops::i32_store8(vm, 0, l107, 49u32, 101i32)?;
                    ops::i32_store8(vm, 0, l107, 50u32, 32i32)?;
                    ops::i32_store8(vm, 0, l107, 51u32, 97i32)?;
                    ops::i32_store8(vm, 0, l107, 52u32, 116i32)?;
                    ops::i32_store8(vm, 0, l107, 53u32, 32i32)?;
                    l108 = l107;
                    s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l109 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l110 = s_i32_1;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l110, 16u32, l108)?;
                    ops::i32_store(vm, 0, l110, 20u32, l109)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l106, l110, host)?;
                    l111 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store8(vm, 0, l112, 0u32, l100)?;
                    ops::i32_store(vm, 0, l112, 4u32, l102)?;
                    ops::i32_store(vm, 0, l112, 8u32, l104)?;
                    ops::i64_store(vm, 0, l112, 16u32, l105)?;
                    ops::i32_store(vm, 0, l112, 24u32, l111)?;
                    l113 = l112;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l113);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l114 = s_i32_1;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l114, 16u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l114, host)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l116 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l117 = s_i32_0;
                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                    l118 = l117;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                    l120 = l119;
                    l121 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l123 = s_i32_1;
                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                    ops::i32_store(vm, 0, l123, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l123, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l123, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l123, 24u32, 8387498146749097760i64)?;
                    ops::i64_store(vm, 0, l123, 32u32, 7594316270550413925i64)?;
                    ops::i32_store8(vm, 0, l123, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l123, 41u32, 103i32)?;
                    ops::i32_store8(vm, 0, l123, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l123, 43u32, 39i32)?;
                    l124 = l123;
                    s_i32_1 = ops::i32_load(vm, 0, l81, 4u32)?;
                    l125 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l126 = s_i32_1;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l126, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l126, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l126, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l126, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l126, 20u32, 32i32)?;
                    l127 = l126;
                    s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l128 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l129 = s_i32_1;
                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                    ops::i32_store(vm, 0, l129, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l129, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l129, 16u32, l124)?;
                    ops::i32_store(vm, 0, l129, 20u32, l125)?;
                    ops::i32_store(vm, 0, l129, 24u32, l127)?;
                    ops::i32_store(vm, 0, l129, 28u32, l128)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l122, l129, host)?;
                    l130 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store8(vm, 0, l131, 0u32, l116)?;
                    ops::i32_store(vm, 0, l131, 4u32, l118)?;
                    ops::i32_store(vm, 0, l131, 8u32, l120)?;
                    ops::i64_store(vm, 0, l131, 16u32, l121)?;
                    ops::i32_store(vm, 0, l131, 24u32, l130)?;
                    l132 = l131;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l132);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
            l133 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l133, 47i32, host)?;
            l134 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l135 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                    l137 = l136;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                    l139 = l138;
                    l140 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l141 = s_i32_0;
                    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l142 = s_i32_1;
                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                    ops::i32_store(vm, 0, l142, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l142, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l142, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l142, 24u32, 2334956330750470498i64)?;
                    ops::i32_store8(vm, 0, l142, 32u32, 39i32)?;
                    l143 = l142;
                    l144 = l133;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l145 = s_i32_1;
                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                    ops::i32_store(vm, 0, l145, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l145, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l145, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l145, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l145, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l145, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l145, 20u32, 32i32)?;
                    l146 = l145;
                    s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l147 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l148 = s_i32_1;
                    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                    ops::i32_store(vm, 0, l148, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l148, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l148, 16u32, l143)?;
                    ops::i32_store(vm, 0, l148, 20u32, l144)?;
                    ops::i32_store(vm, 0, l148, 24u32, l146)?;
                    ops::i32_store(vm, 0, l148, 28u32, l147)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l141, l148, host)?;
                    l149 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store8(vm, 0, l150, 0u32, l135)?;
                    ops::i32_store(vm, 0, l150, 4u32, l137)?;
                    ops::i32_store(vm, 0, l150, 8u32, l139)?;
                    ops::i64_store(vm, 0, l150, 16u32, l140)?;
                    ops::i32_store(vm, 0, l150, 24u32, l149)?;
                    l151 = l150;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l151);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l152 = s_i32_3;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l152, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l152, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l152, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l152, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l152, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l152, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l152, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 14usize, l133, s_i64_1, s_i64_2, l152, host)?;
            l153 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l154 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    l156 = l155;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                    l158 = l157;
                    l159 = l64;
                    l160 = l153;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store8(vm, 0, l161, 0u32, l154)?;
                    ops::i32_store(vm, 0, l161, 4u32, l156)?;
                    ops::i32_store(vm, 0, l161, 8u32, l158)?;
                    ops::i64_store(vm, 0, l161, 16u32, l159)?;
                    ops::i32_store(vm, 0, l161, 24u32, l160)?;
                    l162 = l161;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l162);
                } else {
                }
            }
            l163 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l164 = s_i32_0;
            l165 = l133;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l64, 1i64, host)?;
            l166 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            l168 = l167;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l169 = s_i32_0;
            ops::i32_store8(vm, 0, l169, 0u32, l163)?;
            ops::i32_store(vm, 0, l169, 4u32, l164)?;
            ops::i32_store(vm, 0, l169, 8u32, l165)?;
            ops::i64_store(vm, 0, l169, 16u32, l166)?;
            ops::i32_store(vm, 0, l169, 24u32, l168)?;
            l170 = l169;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l170);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l171 = s_i32_1;
    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
    ops::i32_store(vm, 0, l171, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l171, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l171, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l51, l171, host)?;
    l172 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l172, 0u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l173 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l174 = s_i32_0;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            l175 = l174;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l176 = s_i32_0;
            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
            l177 = l176;
            l178 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l179 = s_i32_0;
            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
            ops::i32_store(vm, 0, l179, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l179, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l180 = s_i32_1;
            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
            ops::i32_store(vm, 0, l180, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l180, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l180, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l180, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l180, 32u32, 7594316270550413925i64)?;
            ops::i32_store8(vm, 0, l180, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l180, 41u32, 103i32)?;
            ops::i32_store8(vm, 0, l180, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l180, 43u32, 39i32)?;
            l181 = l180;
            l182 = l51;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l183 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
            ops::i32_store(vm, 0, l183, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l183, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l183, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l183, 17u32, 32i32)?;
            l184 = l183;
            l185 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l186 = s_i32_1;
            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
            ops::i32_store(vm, 0, l186, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l186, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l186, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l186, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l186, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l186, 19u32, 32i32)?;
            l187 = l186;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            l188 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l189 = s_i32_1;
            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
            ops::i32_store(vm, 0, l189, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l189, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l189, 16u32, l181)?;
            ops::i32_store(vm, 0, l189, 20u32, l182)?;
            ops::i32_store(vm, 0, l189, 24u32, l184)?;
            ops::i32_store(vm, 0, l189, 28u32, l185)?;
            ops::i32_store(vm, 0, l189, 32u32, l187)?;
            ops::i32_store(vm, 0, l189, 36u32, l188)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l179, l189, host)?;
            l190 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l191 = s_i32_0;
            ops::i32_store8(vm, 0, l191, 0u32, l173)?;
            ops::i32_store(vm, 0, l191, 4u32, l175)?;
            ops::i32_store(vm, 0, l191, 8u32, l177)?;
            ops::i64_store(vm, 0, l191, 16u32, l178)?;
            ops::i32_store(vm, 0, l191, 24u32, l190)?;
            l192 = l191;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l192);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, s_i32_0, l32, l33, host)?;
    l193 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l193, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l194 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l195 = s_i32_0;
            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
            ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
            l196 = l195;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
            ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
            l198 = l197;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l14, 1i64, host)?;
            l199 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l193, 12u32)?;
            l200 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l201 = s_i32_0;
            ops::i32_store8(vm, 0, l201, 0u32, l194)?;
            ops::i32_store(vm, 0, l201, 4u32, l196)?;
            ops::i32_store(vm, 0, l201, 8u32, l198)?;
            ops::i64_store(vm, 0, l201, 16u32, l199)?;
            ops::i32_store(vm, 0, l201, 24u32, l200)?;
            l202 = l201;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l202);
        } else {
        }
    }
    l203 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l193, 4u32)?;
    l204 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l193, 8u32)?;
    l205 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l14, 1i64, host)?;
    l206 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l207 = s_i32_0;
    ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
    ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
    l208 = l207;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l209 = s_i32_0;
    ops::i32_store8(vm, 0, l209, 0u32, l203)?;
    ops::i32_store(vm, 0, l209, 4u32, l204)?;
    ops::i32_store(vm, 0, l209, 8u32, l205)?;
    ops::i64_store(vm, 0, l209, 16u32, l206)?;
    ops::i32_store(vm, 0, l209, 24u32, l208)?;
    l210 = l209;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l210);
    }

    #[inline(never)]
    pub fn f_d0b82160013a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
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
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l14 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 5789751322986311456i64)?;
            ops::i64_store(vm, 0, l22, 40u32, 2316932053765861189i64)?;
            l23 = l22;
            l24 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l25, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l25, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l25, 26u32, 70i32)?;
            l26 = l25;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l23)?;
            ops::i32_store(vm, 0, l27, 20u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l15)?;
            ops::i32_store(vm, 0, l29, 4u32, l17)?;
            ops::i32_store(vm, 0, l29, 8u32, l19)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l29, 16u32, l20)?;
            ops::i32_store(vm, 0, l29, 24u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l14, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l32 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            l37 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l39, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l39, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l39, 32u32, 5789751322986311456i64)?;
            ops::i64_store(vm, 0, l39, 40u32, 2316932053765861189i64)?;
            l40 = l39;
            l41 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l42, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l42, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l42, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l42, 19u32, 32i32)?;
            l43 = l42;
            s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l44 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l45, 16u32, l40)?;
            ops::i32_store(vm, 0, l45, 20u32, l41)?;
            ops::i32_store(vm, 0, l45, 24u32, l43)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l45, 28u32, l44)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l38, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l32)?;
            ops::i32_store(vm, 0, l47, 4u32, l34)?;
            ops::i32_store(vm, 0, l47, 8u32, l36)?;
            ops::i64_store(vm, 0, l47, 16u32, l37)?;
            ops::i32_store(vm, 0, l47, 24u32, l46)?;
            l48 = l47;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l48);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l49 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l50 = s_i32_1;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l50, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l49, l50, host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l52, 47i32, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l54 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    l59 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 2838795405354805024i64)?;
                    ops::i32_store8(vm, 0, l61, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l61, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l61, 34u32, 114i32)?;
                    ops::i32_store8(vm, 0, l61, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l61, 36u32, 39i32)?;
                    ops::i32_store8(vm, 0, l61, 37u32, 84i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l62 = s_i32_2;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 22i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 7308604896159551577i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 7598819853036232743i64)?;
                    ops::i32_store8(vm, 0, l62, 32u32, 102i32)?;
                    ops::i32_store8(vm, 0, l62, 33u32, 105i32)?;
                    ops::i32_store8(vm, 0, l62, 34u32, 101i32)?;
                    ops::i32_store8(vm, 0, l62, 35u32, 114i32)?;
                    ops::i32_store8(vm, 0, l62, 36u32, 32i32)?;
                    ops::i32_store8(vm, 0, l62, 37u32, 97i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                    l63 = s_i32_3;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l63, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l63, 17u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l61, s_i32_2, host)?;
                    l64 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l65 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l66, 24u32, 39i32)?;
                    l67 = l66;
                    l68 = l49;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l69, 16u32, 39i32)?;
                    l70 = l69;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l71, 16u32, l64)?;
                    ops::i32_store(vm, 0, l71, 20u32, l65)?;
                    ops::i32_store(vm, 0, l71, 24u32, l67)?;
                    ops::i32_store(vm, 0, l71, 28u32, l68)?;
                    ops::i32_store(vm, 0, l71, 32u32, l70)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l60, l71, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l54)?;
                    ops::i32_store(vm, 0, l73, 4u32, l56)?;
                    ops::i32_store(vm, 0, l73, 8u32, l58)?;
                    ops::i64_store(vm, 0, l73, 16u32, l59)?;
                    ops::i32_store(vm, 0, l73, 24u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l74);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l75 = s_i32_3;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l75, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l75, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l75, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l75, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l75, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l52, s_i64_1, s_i64_2, l75, host)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
            'blk_6: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l77 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    l82 = l14;
                    l83 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l77)?;
                    ops::i32_store(vm, 0, l84, 4u32, l79)?;
                    ops::i32_store(vm, 0, l84, 8u32, l81)?;
                    ops::i64_store(vm, 0, l84, 16u32, l82)?;
                    ops::i32_store(vm, 0, l84, 24u32, l83)?;
                    l85 = l84;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l85);
                } else {
                }
            }
            l86 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l87 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 16u32, l87)?;
            l89 = l88;
            l90 = l52;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l14, 1i64, host)?;
            l91 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l94 = s_i32_0;
            ops::i32_store8(vm, 0, l94, 0u32, l86)?;
            ops::i32_store(vm, 0, l94, 4u32, l89)?;
            ops::i32_store(vm, 0, l94, 8u32, l90)?;
            ops::i64_store(vm, 0, l94, 16u32, l91)?;
            ops::i32_store(vm, 0, l94, 24u32, l93)?;
            l95 = l94;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l95);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l14, l2, host)?;
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l97 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            s_i64_0 = ops::i64_load(vm, 0, l96, 32u32)?;
            l102 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l96, 40u32)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l97)?;
            ops::i32_store(vm, 0, l104, 4u32, l99)?;
            ops::i32_store(vm, 0, l104, 8u32, l101)?;
            ops::i64_store(vm, 0, l104, 16u32, l102)?;
            ops::i32_store(vm, 0, l104, 24u32, l103)?;
            l105 = l104;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l105);
        } else {
        }
    }
    l106 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
    l108 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l96, 32u32)?;
    l109 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l112 = s_i32_0;
    ops::i32_store8(vm, 0, l112, 0u32, l106)?;
    ops::i32_store(vm, 0, l112, 4u32, l107)?;
    ops::i32_store(vm, 0, l112, 8u32, l108)?;
    ops::i64_store(vm, 0, l112, 16u32, l109)?;
    ops::i32_store(vm, 0, l112, 24u32, l111)?;
    vm.deduct_1(host)?;
    l113 = l112;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l113);
    }

    #[inline(never)]
    pub fn f_48571660fd40(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 47i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 19u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l7 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    l9 = l8;
                    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store8(vm, 0, l11, 0u32, l7)?;
                    ops::i32_store(vm, 0, l11, 4u32, l9)?;
                    ops::i32_store(vm, 0, l11, 8u32, l10)?;
                    l12 = l11;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l12);
                } else {
                }
            }
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l14 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 16u32, l14)?;
            ops::i32_store(vm, 0, l16, 20u32, l15)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, s_i32_1, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l13)?;
            ops::i32_store(vm, 0, l20, 4u32, l17)?;
            ops::i32_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l22 = s_i32_1;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l22, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, 47i32, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 37i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l30, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l30, 24u32, 2838795405354805024i64)?;
                    ops::i32_store8(vm, 0, l30, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l30, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l30, 34u32, 114i32)?;
                    ops::i32_store8(vm, 0, l30, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l30, 36u32, 39i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l31 = s_i32_2;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l31, 16u32, 8027793038118183983i64)?;
                    ops::i64_store(vm, 0, l31, 24u32, 2827808041278665842i64)?;
                    ops::i32_store8(vm, 0, l31, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l31, 33u32, 97i32)?;
                    ops::i32_store8(vm, 0, l31, 34u32, 116i32)?;
                    ops::i32_store8(vm, 0, l31, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l30, l31, host)?;
                    l32 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l1, l2, host)?;
                    l33 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 39i32)?;
                    l35 = l34;
                    l36 = l0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l37, 16u32, 39i32)?;
                    l38 = l37;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l39, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l26)?;
                    ops::i32_store(vm, 0, l41, 4u32, l28)?;
                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l42);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l43 = s_i32_3;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l43, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l43, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l43, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l43, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l43, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l43, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l43, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l24, l1, l2, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    l48 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l45)?;
                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l50);
                } else {
                }
            }
            l51 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l52 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            vm.deduct_1(host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l54, 16u32, l52)?;
            ops::i32_store(vm, 0, l54, 20u32, l53)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l24, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, s_i32_1, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store8(vm, 0, l58, 0u32, l51)?;
            ops::i32_store(vm, 0, l58, 4u32, l55)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l60, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l60, l0, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    l62 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_ge_u(l62, 3i64) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l62, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l61, s_i64_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l63 = s_i32_1;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l63, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l63, 17u32, 99i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l63, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l62, 2i64, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l61, 0i64, s_i64_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l1, l2, host)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l65 = l64;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l65);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l62, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l61, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l67)?;
                    ops::i32_store(vm, 0, l71, 4u32, l69)?;
                    ops::i32_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l72);
                } else {
                }
            }
            l73 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l75, 16u32, l74)?;
            s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l75, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l73)?;
            ops::i32_store(vm, 0, l79, 4u32, l76)?;
            ops::i32_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l0, l1, l2, host)?;
    l81 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            s_i32_0 = ops::i32_load(vm, 0, l81, 12u32)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l82)?;
            ops::i32_store(vm, 0, l86, 4u32, l84)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l87);
        } else {
        }
    }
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
    s_i32_1 = ops::i32_load(vm, 0, l81, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l90, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l81, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l94 = s_i32_0;
    ops::i32_store8(vm, 0, l94, 0u32, l88)?;
    ops::i32_store(vm, 0, l94, 4u32, l91)?;
    ops::i32_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_d39069e581a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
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
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 1i64;
            l10 = 1i64;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 8463496726545265440i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 4995107121216382322i64)?;
            ops::i64_store(vm, 0, l12, 48u32, 7881701972331615572i64)?;
            ops::i32_store8(vm, 0, l12, 56u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 57u32, 39i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l4)?;
            ops::i32_store(vm, 0, l14, 4u32, l6)?;
            ops::i32_store(vm, 0, l14, 8u32, l8)?;
            ops::i64_store(vm, 0, l14, 16u32, l9)?;
            ops::i64_store(vm, 0, l14, 24u32, l10)?;
            ops::i64_store(vm, 0, l14, 32u32, l11)?;
            ops::i32_store(vm, 0, l14, 40u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l16 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l16, 24u32)?;
    l17 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l16, 32u32)?;
    l18 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            l24 = l17;
            l25 = l18;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 8463496726545265440i64)?;
            ops::i32_store8(vm, 0, l28, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l28, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l28, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 19i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 5932740740838815271i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 2316932053765861198i64)?;
            ops::i32_store8(vm, 0, l29, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l29, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l28, l29, host)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            l31 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l32, 16u32, l30)?;
            ops::i32_store(vm, 0, l32, 20u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l19)?;
            ops::i32_store(vm, 0, l34, 4u32, l21)?;
            ops::i32_store(vm, 0, l34, 8u32, l23)?;
            ops::i64_store(vm, 0, l34, 16u32, l24)?;
            ops::i64_store(vm, 0, l34, 24u32, l25)?;
            ops::i64_store(vm, 0, l34, 32u32, l26)?;
            ops::i32_store(vm, 0, l34, 40u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l36 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l37 = s_i32_1;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l37, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l37, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l36, l37, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 0i32, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
                    l40 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, 4i64, host)?;
                    l41 = s_i32_0;
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(1i32) != 0 {
                                break 'blk_5;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l40, host)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l43 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                    l45 = l44;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    l48 = l17;
                                    l49 = l18;
                                    s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
                                    l50 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 16u32)?;
                                    l51 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store8(vm, 0, l52, 0u32, l43)?;
                                    ops::i32_store(vm, 0, l52, 4u32, l45)?;
                                    ops::i32_store(vm, 0, l52, 8u32, l47)?;
                                    ops::i64_store(vm, 0, l52, 16u32, l48)?;
                                    ops::i64_store(vm, 0, l52, 24u32, l49)?;
                                    ops::i64_store(vm, 0, l52, 32u32, l50)?;
                                    ops::i32_store(vm, 0, l52, 40u32, l51)?;
                                    l53 = l52;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l53);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
                            l40 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_8: {
                                if ops::i64_ge_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l54 = 0i32;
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
                                    l59 = l17;
                                    l60 = l18;
                                    l61 = l40;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l62 = s_i32_0;
                                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                                    l63 = s_i32_1;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 31i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 31i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l63, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l63, 24u32, 2316884787986704160i64)?;
                                    ops::i64_store(vm, 0, l63, 32u32, 8367809545530271090i64)?;
                                    ops::i32_store8(vm, 0, l63, 40u32, 121i32)?;
                                    ops::i32_store8(vm, 0, l63, 41u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l63, 42u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l63, 43u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l63, 44u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l63, 45u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l63, 46u32, 32i32)?;
                                    l64 = l63;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
                                    l65 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                    l66 = s_i32_1;
                                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                    ops::i32_store(vm, 0, l66, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l66, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l66, 16u32, l64)?;
                                    ops::i32_store(vm, 0, l66, 20u32, l65)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l62, l66, host)?;
                                    l67 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store8(vm, 0, l68, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l68, 4u32, l56)?;
                                    ops::i32_store(vm, 0, l68, 8u32, l58)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l68, 16u32, l59)?;
                                    ops::i64_store(vm, 0, l68, 24u32, l60)?;
                                    ops::i64_store(vm, 0, l68, 32u32, l61)?;
                                    ops::i32_store(vm, 0, l68, 40u32, l67)?;
                                    l69 = l68;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l69);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l40, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l41, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
                                    l71 = s_i32_0;
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l40, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 16usize, l0, s_i64_1, l70, 1i32, l2, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                                    'blk_10: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l73 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l74 = s_i32_0;
                                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                            l75 = l74;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l76 = s_i32_0;
                                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                            l77 = l76;
                                            l78 = l17;
                                            l79 = l18;
                                            s_i64_0 = ops::i64_load(vm, 0, l72, 8u32)?;
                                            l80 = s_i64_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l72, 16u32)?;
                                            l81 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                            l82 = s_i32_0;
                                            ops::i32_store8(vm, 0, l82, 0u32, l73)?;
                                            ops::i32_store(vm, 0, l82, 4u32, l75)?;
                                            ops::i32_store(vm, 0, l82, 8u32, l77)?;
                                            ops::i64_store(vm, 0, l82, 16u32, l78)?;
                                            ops::i64_store(vm, 0, l82, 24u32, l79)?;
                                            ops::i64_store(vm, 0, l82, 32u32, l80)?;
                                            ops::i32_store(vm, 0, l82, 40u32, l81)?;
                                            l83 = l82;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l83);
                                        } else {
                                        }
                                    }
                                    l84 = 1i32;
                                    l85 = l71;
                                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                                    l86 = s_i32_0;
                                    l87 = l17;
                                    l88 = l18;
                                    s_i64_0 = ops::i64_load(vm, 0, l72, 8u32)?;
                                    l89 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                    l91 = l90;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store8(vm, 0, l92, 0u32, l84)?;
                                    ops::i32_store(vm, 0, l92, 4u32, l85)?;
                                    ops::i32_store(vm, 0, l92, 8u32, l86)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l92, 16u32, l87)?;
                                    ops::i64_store(vm, 0, l92, 24u32, l88)?;
                                    ops::i64_store(vm, 0, l92, 32u32, l89)?;
                                    ops::i32_store(vm, 0, l92, 40u32, l91)?;
                                    l93 = l92;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l93);
                                } else {
                                }
                            }
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
                            l94 = s_i32_2;
                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                            ops::i32_store(vm, 0, l94, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l94, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l94, 16u32, 7814625398401037684i64)?;
                            ops::i32_store8(vm, 0, l94, 24u32, 111i32)?;
                            ops::i32_store8(vm, 0, l94, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l94, 26u32, 32i32)?;
                            ops::i32_store8(vm, 0, l94, 27u32, 116i32)?;
                            ops::i32_store8(vm, 0, l94, 28u32, 121i32)?;
                            ops::i32_store8(vm, 0, l94, 29u32, 112i32)?;
                            ops::i32_store8(vm, 0, l94, 30u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 17usize, l0, l40, l94, host)?;
                            l95 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l96 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                    l100 = l99;
                                    l101 = l17;
                                    l102 = l18;
                                    s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
                                    l103 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l95, 24u32)?;
                                    l104 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store8(vm, 0, l105, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l105, 4u32, l98)?;
                                    ops::i32_store(vm, 0, l105, 8u32, l100)?;
                                    ops::i64_store(vm, 0, l105, 16u32, l101)?;
                                    ops::i64_store(vm, 0, l105, 24u32, l102)?;
                                    ops::i64_store(vm, 0, l105, 32u32, l103)?;
                                    ops::i32_store(vm, 0, l105, 40u32, l104)?;
                                    l106 = l105;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l106);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l41, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
                            l40 = s_i64_0;
                            continue 'blk_6;
                            break 'blk_6;
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
    ops::i32_store(vm, 0, l107, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l107, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l107, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l107, l36, host)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
    l109 = ops::i64_extend_i32_u(s_i32_0);
    'blk_12: {
        if ops::i64_lt_u(l109, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l108, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 118i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, l110, host)?;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l111 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l112 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            l113 = l112;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            l116 = l17;
            l117 = l18;
            l118 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l120 = s_i32_1;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l120, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l120, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l120, 32u32, 8463496726545265440i64)?;
            ops::i32_store8(vm, 0, l120, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l120, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l120, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l121 = s_i32_2;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l121, 16u32, 5932740740838815271i64)?;
            ops::i64_store(vm, 0, l121, 24u32, 2316932053765861198i64)?;
            ops::i32_store8(vm, 0, l121, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l121, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l121, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l120, l121, host)?;
            l122 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            l123 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l124 = s_i32_1;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l124, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l124, 24u32, 39i32)?;
            l125 = l124;
            l126 = l36;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l127 = s_i32_1;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l127, 16u32, 39i32)?;
            l128 = l127;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l129 = s_i32_1;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l129, 16u32, l122)?;
            ops::i32_store(vm, 0, l129, 20u32, l123)?;
            ops::i32_store(vm, 0, l129, 24u32, l125)?;
            ops::i32_store(vm, 0, l129, 28u32, l126)?;
            ops::i32_store(vm, 0, l129, 32u32, l128)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l119, l129, host)?;
            l130 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l131 = s_i32_0;
            ops::i32_store8(vm, 0, l131, 0u32, l111)?;
            ops::i32_store(vm, 0, l131, 4u32, l113)?;
            ops::i32_store(vm, 0, l131, 8u32, l115)?;
            ops::i64_store(vm, 0, l131, 16u32, l116)?;
            ops::i64_store(vm, 0, l131, 24u32, l117)?;
            ops::i64_store(vm, 0, l131, 32u32, l118)?;
            ops::i32_store(vm, 0, l131, 40u32, l130)?;
            l132 = l131;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l132);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 21usize, l109, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l108, s_i64_1, host)?;
    l133 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 22usize, l133, l17, l18, l2, host)?;
    l134 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l134, 4u32)?;
    'blk_14: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l135 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            l139 = l138;
            l140 = l17;
            l141 = l18;
            l142 = l1;
            l143 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l144 = s_i32_0;
            ops::i32_store8(vm, 0, l144, 0u32, l135)?;
            ops::i32_store(vm, 0, l144, 4u32, l137)?;
            ops::i32_store(vm, 0, l144, 8u32, l139)?;
            ops::i64_store(vm, 0, l144, 16u32, l140)?;
            ops::i64_store(vm, 0, l144, 24u32, l141)?;
            ops::i64_store(vm, 0, l144, 32u32, l142)?;
            ops::i32_store(vm, 0, l144, 40u32, l143)?;
            l145 = l144;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l145);
        } else {
        }
    }
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 21usize, l109, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 23usize, l108, 1i64, s_i64_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 24usize, s_i32_0, l17, l18, host)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l147 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l148 = s_i32_0;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            l149 = l148;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l150 = s_i32_0;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            l151 = l150;
            l152 = l17;
            l153 = l18;
            l154 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l156 = s_i32_0;
            ops::i32_store8(vm, 0, l156, 0u32, l147)?;
            ops::i32_store(vm, 0, l156, 4u32, l149)?;
            ops::i32_store(vm, 0, l156, 8u32, l151)?;
            ops::i64_store(vm, 0, l156, 16u32, l152)?;
            ops::i64_store(vm, 0, l156, 24u32, l153)?;
            ops::i64_store(vm, 0, l156, 32u32, l154)?;
            ops::i32_store(vm, 0, l156, 40u32, l155)?;
            l157 = l156;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l157);
        } else {
        }
    }
    l158 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
    l159 = s_i32_0;
    l160 = l133;
    l161 = l17;
    l162 = l18;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
    l163 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
    l165 = l164;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l166 = s_i32_0;
    ops::i32_store8(vm, 0, l166, 0u32, l158)?;
    ops::i32_store(vm, 0, l166, 4u32, l159)?;
    ops::i32_store(vm, 0, l166, 8u32, l160)?;
    ops::i64_store(vm, 0, l166, 16u32, l161)?;
    ops::i64_store(vm, 0, l166, 24u32, l162)?;
    ops::i64_store(vm, 0, l166, 32u32, l163)?;
    ops::i32_store(vm, 0, l166, 40u32, l165)?;
    l167 = l166;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l167);
    }

    #[inline(never)]
    pub fn f_b2efa7accdd6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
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
            l6 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l7 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i32, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 47i32)?;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l5, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, s_i32_0, s_i64_1, s_i64_2, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l14 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l14);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l1, l2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_53fb5c9fd723(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 0i32;
            l7 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 1u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l9)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 47i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, s_i32_1, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_lt_u(l16, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l15, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l17, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l15, s_i64_1, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                    l18 = s_i32_1;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l18, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l18, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l18, 18u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l18, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = 0i32;
            l20 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l19)?;
            ops::i32_store8(vm, 0, l25, 1u32, l20)?;
            ops::i32_store(vm, 0, l25, 4u32, l22)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l15, 1i64, l16, host)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l1, l2, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = 1i32;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l28)?;
            ops::i32_store8(vm, 0, l33, 1u32, l29)?;
            ops::i32_store(vm, 0, l33, 4u32, l31)?;
            ops::i32_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l34);
        } else {
        }
    }
    l35 = 1i32;
    l36 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l40 = s_i32_0;
    ops::i32_store8(vm, 0, l40, 0u32, l35)?;
    ops::i32_store8(vm, 0, l40, 1u32, l36)?;
    ops::i32_store(vm, 0, l40, 4u32, l37)?;
    ops::i32_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_16153a35ea9f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l8, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l13, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l13, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l13, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l14)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 122i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l18, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l23, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l23, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l23, 18u32, 122i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l23, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            vm.deduct_1(host)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l28 = s_i32_1;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 6i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l28, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l28, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l28, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l28, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l28, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l28, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l28, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l28, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l29 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l33 = s_i32_1;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l33, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l33, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l33, 18u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l33, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l34)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l38, 16u32, 8819566986756781410i64)?;
    ops::i32_store8(vm, 0, l38, 24u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l38, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 17i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 17i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l43, 16u32, 4860636777438864754i64)?;
    ops::i64_store(vm, 0, l43, 24u32, 8388354980832178273i64)?;
    ops::i32_store8(vm, 0, l43, 32u32, 121i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l43, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l44 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l47);
        } else {
        }
    }
    l48 = 0i32;
    l49 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l48)?;
    ops::i32_store(vm, 0, l50, 4u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_18600e12355f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l13, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l13, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l13, 18u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l14)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 118i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l18, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l23, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l23, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l23, 18u32, 109i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l23, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l28 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l28, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l28, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l28, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l28, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l28, 20u32, 65i32)?;
    ops::i32_store8(vm, 0, l28, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l28, 22u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l28, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l29 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l33 = s_i32_1;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l33, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l33, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l33, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l33, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l33, 20u32, 83i32)?;
    ops::i32_store8(vm, 0, l33, 21u32, 117i32)?;
    ops::i32_store8(vm, 0, l33, 22u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l33, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l34)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l38, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l38, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l38, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l38, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l38, 20u32, 77i32)?;
    ops::i32_store8(vm, 0, l38, 21u32, 117i32)?;
    ops::i32_store8(vm, 0, l38, 22u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l38, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 65i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l43, 21u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l43, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l44 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l48, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l48, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l48, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l48, 19u32, 79i32)?;
    ops::i32_store8(vm, 0, l48, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l48, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l49 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l49)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l53 = s_i32_1;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l53, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l53, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l53, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l53, 19u32, 88i32)?;
    ops::i32_store8(vm, 0, l53, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l53, 21u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l53, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l54 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l54)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l58 = s_i32_1;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l58, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l58, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l58, 18u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l58, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l59 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l59)?;
            ops::i32_store(vm, 0, l61, 4u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l62);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l63 = s_i32_1;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l63, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l63, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l63, 18u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l63, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l64 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l66 = s_i32_0;
            ops::i32_store8(vm, 0, l66, 0u32, l64)?;
            ops::i32_store(vm, 0, l66, 4u32, l65)?;
            l67 = l66;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l67);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l68 = s_i32_1;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l68, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l68, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l68, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l68, 19u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l68, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l69 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l69)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l72);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l73 = s_i32_1;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l73, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l73, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l73, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l73, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l73, 19u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l73, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l74 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l74)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l78 = s_i32_1;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l78, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l78, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l78, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l78, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l79 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l81 = s_i32_0;
            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
            ops::i32_store(vm, 0, l81, 4u32, l80)?;
            l82 = l81;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l82);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l83 = s_i32_1;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l83, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l83, 17u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l83, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l84 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l84)?;
            ops::i32_store(vm, 0, l86, 4u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l88 = s_i32_1;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l88, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l88, 17u32, 113i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l88, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l89 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l89)?;
            ops::i32_store(vm, 0, l91, 4u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l92);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l93 = s_i32_1;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l93, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l93, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l93, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l94 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l94)?;
            ops::i32_store(vm, 0, l96, 4u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l97);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l98 = s_i32_1;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l98, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l98, 17u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l98, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l99 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
            l100 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l101 = s_i32_0;
            ops::i32_store8(vm, 0, l101, 0u32, l99)?;
            ops::i32_store(vm, 0, l101, 4u32, l100)?;
            l102 = l101;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l102);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l103 = s_i32_1;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l103, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l103, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l103, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            l104 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
            l105 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l106 = s_i32_0;
            ops::i32_store8(vm, 0, l106, 0u32, l104)?;
            ops::i32_store(vm, 0, l106, 4u32, l105)?;
            l107 = l106;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l107);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l108 = s_i32_1;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l108, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l108, 17u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l108, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            l109 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 22usize)?;
            l110 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l111 = s_i32_0;
            ops::i32_store8(vm, 0, l111, 0u32, l109)?;
            ops::i32_store(vm, 0, l111, 4u32, l110)?;
            l112 = l111;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l112);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l113 = s_i32_1;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l113, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l113, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l113, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            l114 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 23usize)?;
            l115 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l116 = s_i32_0;
            ops::i32_store8(vm, 0, l116, 0u32, l114)?;
            ops::i32_store(vm, 0, l116, 4u32, l115)?;
            l117 = l116;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l117);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l118 = s_i32_1;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l118, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l118, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l118, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l118, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l119 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 24usize)?;
            l120 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l121 = s_i32_0;
            ops::i32_store8(vm, 0, l121, 0u32, l119)?;
            ops::i32_store(vm, 0, l121, 4u32, l120)?;
            l122 = l121;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l122);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l123 = s_i32_1;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l123, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l123, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l123, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l123, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l123, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l123, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l123, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            l124 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 25usize)?;
            l125 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l126 = s_i32_0;
            ops::i32_store8(vm, 0, l126, 0u32, l124)?;
            ops::i32_store(vm, 0, l126, 4u32, l125)?;
            l127 = l126;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l127);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l128 = s_i32_1;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 7i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l128, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l128, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l128, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l128, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l128, 19u32, 70i32)?;
    ops::i32_store8(vm, 0, l128, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l128, 21u32, 108i32)?;
    ops::i32_store8(vm, 0, l128, 22u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l128, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l129 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 26usize)?;
            l130 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l131 = s_i32_0;
            ops::i32_store8(vm, 0, l131, 0u32, l129)?;
            ops::i32_store(vm, 0, l131, 4u32, l130)?;
            l132 = l131;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l132);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l133 = s_i32_1;
    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
    ops::i32_store(vm, 0, l133, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l133, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l133, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l133, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l133, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l133, 19u32, 80i32)?;
    ops::i32_store8(vm, 0, l133, 20u32, 117i32)?;
    ops::i32_store8(vm, 0, l133, 21u32, 115i32)?;
    ops::i32_store8(vm, 0, l133, 22u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l133, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            l134 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 27usize)?;
            l135 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l136 = s_i32_0;
            ops::i32_store8(vm, 0, l136, 0u32, l134)?;
            ops::i32_store(vm, 0, l136, 4u32, l135)?;
            l137 = l136;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l137);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
    l138 = s_i32_1;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l138, 16u32, 7954892376729089378i64)?;
    ops::i32_store8(vm, 0, l138, 24u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l138, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            l139 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 28usize)?;
            l140 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l141 = s_i32_0;
            ops::i32_store8(vm, 0, l141, 0u32, l139)?;
            ops::i32_store(vm, 0, l141, 4u32, l140)?;
            l142 = l141;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l142);
        } else {
        }
    }
    l143 = 0i32;
    l144 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l145 = s_i32_0;
    ops::i32_store8(vm, 0, l145, 0u32, l143)?;
    ops::i32_store(vm, 0, l145, 4u32, l144)?;
    l146 = l145;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_994781be21d8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l3, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l3, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 83i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l8, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 0i32;
    l14 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
    ops::i32_store(vm, 0, l15, 4u32, l14)?;
    l16 = l15;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_f52a71722c46(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l6 = 0i32;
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l10 = s_i32_1;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l10, 16u32, 8751655681904373061i64)?;
            ops::i32_store8(vm, 0, l10, 24u32, 112i32)?;
            ops::i32_store8(vm, 0, l10, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l10, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l10, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l10, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l10, 29u32, 32i32)?;
            l11 = l10;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            l12 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 16u32, l11)?;
            ops::i32_store(vm, 0, l13, 20u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l6)?;
            ops::i32_store(vm, 0, l15, 4u32, l8)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, 0i64, host)?;
    l17 = s_i32_0;
    'blk_2: {
        if ops::i64_eq(l5, 1i64) != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l18, 16u32, 98i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l19 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l21, 16u32, l20)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l19)?;
                    ops::i32_store(vm, 0, l25, 4u32, l22)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l27, 16u32, 117i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l27, 17u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l27, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l28 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l30, 16u32, l29)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l28)?;
                    ops::i32_store(vm, 0, l34, 4u32, l31)?;
                    ops::i32_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l35);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l36, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l36, 17u32, 51i32)?;
            ops::i32_store8(vm, 0, l36, 18u32, 50i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l36, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l37 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l39, 16u32, l38)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store8(vm, 0, l43, 0u32, l37)?;
                    ops::i32_store(vm, 0, l43, 4u32, l40)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l45, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l45, 17u32, 51i32)?;
            ops::i32_store8(vm, 0, l45, 18u32, 50i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l45, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l46 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l48, 16u32, l47)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l46)?;
                    ops::i32_store(vm, 0, l52, 4u32, l49)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            vm.deduct_1(host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l54, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l54, 17u32, 54i32)?;
            ops::i32_store8(vm, 0, l54, 18u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l54, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l55 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l57, 16u32, l56)?;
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
                    ops::i32_store8(vm, 0, l61, 0u32, l55)?;
                    ops::i32_store(vm, 0, l61, 4u32, l58)?;
                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l62);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l63 = s_i32_1;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l63, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l63, 17u32, 54i32)?;
            ops::i32_store8(vm, 0, l63, 18u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l63, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l64 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l66, 16u32, l65)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l64)?;
                    ops::i32_store(vm, 0, l70, 4u32, l67)?;
                    ops::i32_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l71);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l72 = s_i32_1;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l72, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l72, 17u32, 49i32)?;
            ops::i32_store8(vm, 0, l72, 18u32, 50i32)?;
            ops::i32_store8(vm, 0, l72, 19u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l72, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l73 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l75, 16u32, l74)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l73)?;
                    ops::i32_store(vm, 0, l79, 4u32, l76)?;
                    ops::i32_store(vm, 0, l79, 8u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l80);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l81 = s_i32_1;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l81, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l81, 17u32, 49i32)?;
            ops::i32_store8(vm, 0, l81, 18u32, 50i32)?;
            ops::i32_store8(vm, 0, l81, 19u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l81, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l82 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l84 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l84, 16u32, l83)?;
                    l85 = l84;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                    l87 = l86;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l82)?;
                    ops::i32_store(vm, 0, l88, 4u32, l85)?;
                    ops::i32_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l89);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l90 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l90, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l90, 17u32, 110i32)?;
            ops::i32_store8(vm, 0, l90, 18u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l90, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l91 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l93, 16u32, l92)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    l96 = l95;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store8(vm, 0, l97, 0u32, l91)?;
                    ops::i32_store(vm, 0, l97, 4u32, l94)?;
                    ops::i32_store(vm, 0, l97, 8u32, l96)?;
                    l98 = l97;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l98);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l99, 16u32, 114i32)?;
            ops::i32_store8(vm, 0, l99, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l99, 18u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l99, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l100 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l102, 16u32, l101)?;
                    l103 = l102;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    l105 = l104;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store8(vm, 0, l106, 0u32, l100)?;
                    ops::i32_store(vm, 0, l106, 4u32, l103)?;
                    ops::i32_store(vm, 0, l106, 8u32, l105)?;
                    l107 = l106;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l107);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l108 = s_i32_1;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l108, 16u32, 118i32)?;
            ops::i32_store8(vm, 0, l108, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l108, 18u32, 105i32)?;
            ops::i32_store8(vm, 0, l108, 19u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l108, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l109 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                    l110 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l111, 16u32, l110)?;
                    l112 = l111;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    l114 = l113;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store8(vm, 0, l115, 0u32, l109)?;
                    ops::i32_store(vm, 0, l115, 4u32, l112)?;
                    ops::i32_store(vm, 0, l115, 8u32, l114)?;
                    l116 = l115;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l116);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l117 = s_i32_1;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l117, 16u32, 110i32)?;
            ops::i32_store8(vm, 0, l117, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l117, 18u32, 118i32)?;
            ops::i32_store8(vm, 0, l117, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l117, 20u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l117, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l118 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
                    l119 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l120 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                    ops::i32_store(vm, 0, l120, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l120, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l120, 16u32, l119)?;
                    l121 = l120;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    l123 = l122;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store8(vm, 0, l124, 0u32, l118)?;
                    ops::i32_store(vm, 0, l124, 4u32, l121)?;
                    ops::i32_store(vm, 0, l124, 8u32, l123)?;
                    l125 = l124;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l125);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l126 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l126, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l126, 17u32, 99i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l126, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l127 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
                    l128 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                    ops::i32_store(vm, 0, l129, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l129, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l129, 16u32, l128)?;
                    l130 = l129;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                    l132 = l131;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store8(vm, 0, l133, 0u32, l127)?;
                    ops::i32_store(vm, 0, l133, 4u32, l130)?;
                    ops::i32_store(vm, 0, l133, 8u32, l132)?;
                    l134 = l133;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l134);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l135 = s_i32_1;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l135, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l135, 17u32, 99i32)?;
            ops::i32_store8(vm, 0, l135, 18u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l135, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l136 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
                    l137 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                    ops::i32_store(vm, 0, l138, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l138, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l138, 16u32, l137)?;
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
                    ops::i32_store8(vm, 0, l142, 0u32, l136)?;
                    ops::i32_store(vm, 0, l142, 4u32, l139)?;
                    ops::i32_store(vm, 0, l142, 8u32, l141)?;
                    l143 = l142;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l143);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l144 = s_i32_1;
            ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
            ops::i32_store(vm, 0, l144, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l144, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l144, 16u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l144, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l145 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
                    l146 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                    ops::i32_store(vm, 0, l147, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l147, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l147, 16u32, l146)?;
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
                    ops::i32_store8(vm, 0, l151, 0u32, l145)?;
                    ops::i32_store(vm, 0, l151, 4u32, l148)?;
                    ops::i32_store(vm, 0, l151, 8u32, l150)?;
                    vm.deduct_1(host)?;
                    l152 = l151;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l152);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l153 = s_i32_1;
            ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
            ops::i32_store(vm, 0, l153, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l153, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l153, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l153, 17u32, 114i32)?;
            ops::i32_store8(vm, 0, l153, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l153, 19u32, 111i32)?;
            ops::i32_store8(vm, 0, l153, 20u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l153, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l154 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
                    l155 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l156 = s_i32_0;
                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                    ops::i32_store(vm, 0, l156, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l156, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l156, 16u32, l155)?;
                    l157 = l156;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l158 = s_i32_0;
                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                    ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                    l159 = l158;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store8(vm, 0, l160, 0u32, l154)?;
                    ops::i32_store(vm, 0, l160, 4u32, l157)?;
                    ops::i32_store(vm, 0, l160, 8u32, l159)?;
                    l161 = l160;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l161);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l162 = s_i32_1;
            ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
            ops::i32_store(vm, 0, l162, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l162, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l162, 16u32, 118i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l162, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l162, 18u32, 101i32)?;
            ops::i32_store8(vm, 0, l162, 19u32, 119i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l162, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l163 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
                    l164 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l165 = s_i32_0;
                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                    ops::i32_store(vm, 0, l165, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l165, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l165, 16u32, l164)?;
                    l166 = l165;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                    l168 = l167;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store8(vm, 0, l169, 0u32, l163)?;
                    ops::i32_store(vm, 0, l169, 4u32, l166)?;
                    ops::i32_store(vm, 0, l169, 8u32, l168)?;
                    l170 = l169;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l170);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
            l171 = s_i32_1;
            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
            ops::i32_store(vm, 0, l171, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l171, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l171, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l171, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l171, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l171, 19u32, 115i32)?;
            ops::i32_store8(vm, 0, l171, 20u32, 111i32)?;
            ops::i32_store8(vm, 0, l171, 21u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l171, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    l172 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
                    l173 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l174 = s_i32_0;
                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                    ops::i32_store(vm, 0, l174, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l174, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l174, 16u32, l173)?;
                    l175 = l174;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store8(vm, 0, l178, 0u32, l172)?;
                    ops::i32_store(vm, 0, l178, 4u32, l175)?;
                    ops::i32_store(vm, 0, l178, 8u32, l177)?;
                    l179 = l178;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l179);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l180 = s_i32_1;
            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
            ops::i32_store(vm, 0, l180, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l180, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l180, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l180, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                    l181 = s_i32_1;
                    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                    ops::i32_store(vm, 0, l181, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l181, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l181, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l181, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l181, 18u32, 102i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l181, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                            l182 = s_i32_1;
                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                            ops::i32_store(vm, 0, l182, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l182, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l182, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l182, 17u32, 117i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l182, 18u32, 112i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l182, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                                    l183 = s_i32_1;
                                    ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
                                    ops::i32_store(vm, 0, l183, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l183, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l183, 16u32, 118i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l183, host)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                                            l184 = s_i32_1;
                                            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                            ops::i32_store(vm, 0, l184, 4u32, 6i32)?;
                                            ops::i32_store(vm, 0, l184, 8u32, 6i32)?;
                                            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l184, 16u32, 111i32)?;
                                            ops::i32_store8(vm, 0, l184, 17u32, 112i32)?;
                                            ops::i32_store8(vm, 0, l184, 18u32, 116i32)?;
                                            ops::i32_store8(vm, 0, l184, 19u32, 105i32)?;
                                            ops::i32_store8(vm, 0, l184, 20u32, 111i32)?;
                                            ops::i32_store8(vm, 0, l184, 21u32, 110i32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l184, host)?;
                                            'blk_25: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                                                    l185 = s_i32_1;
                                                    ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                                                    ops::i32_store(vm, 0, l185, 4u32, 6i32)?;
                                                    ops::i32_store(vm, 0, l185, 8u32, 6i32)?;
                                                    ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l185, 16u32, 114i32)?;
                                                    ops::i32_store8(vm, 0, l185, 17u32, 101i32)?;
                                                    ops::i32_store8(vm, 0, l185, 18u32, 115i32)?;
                                                    ops::i32_store8(vm, 0, l185, 19u32, 117i32)?;
                                                    ops::i32_store8(vm, 0, l185, 20u32, 108i32)?;
                                                    ops::i32_store8(vm, 0, l185, 21u32, 116i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l185, host)?;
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
            'blk_26: {
                if s_i32_0 != 0 {
                    l186 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                    ops::i32_store(vm, 0, l187, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l187, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                    l188 = l187;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l189 = s_i32_0;
                    ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
                    ops::i32_store(vm, 0, l189, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l189, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l190 = s_i32_1;
                    ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
                    ops::i32_store(vm, 0, l190, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l190, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l190, 16u32, 7310579615589884240i64)?;
                    ops::i64_store(vm, 0, l190, 24u32, 8751655591459055986i64)?;
                    ops::i32_store8(vm, 0, l190, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l190, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l190, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l190, 35u32, 39i32)?;
                    l191 = l190;
                    l192 = l17;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l193 = s_i32_1;
                    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                    ops::i32_store(vm, 0, l193, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l193, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l193, 16u32, 8244249722772135975i64)?;
                    ops::i64_store(vm, 0, l193, 24u32, 8104636686847210341i64)?;
                    ops::i64_store(vm, 0, l193, 32u32, 7308626857453232229i64)?;
                    ops::i32_store8(vm, 0, l193, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l193, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l193, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l193, 43u32, 97i32)?;
                    ops::i32_store8(vm, 0, l193, 44u32, 116i32)?;
                    ops::i32_store8(vm, 0, l193, 45u32, 32i32)?;
                    l194 = l193;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
                    l195 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l196 = s_i32_1;
                    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                    ops::i32_store(vm, 0, l196, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l196, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l196, 16u32, l191)?;
                    ops::i32_store(vm, 0, l196, 20u32, l192)?;
                    ops::i32_store(vm, 0, l196, 24u32, l194)?;
                    ops::i32_store(vm, 0, l196, 28u32, l195)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l189, l196, host)?;
                    l197 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l198 = s_i32_0;
                    ops::i32_store8(vm, 0, l198, 0u32, l186)?;
                    ops::i32_store(vm, 0, l198, 4u32, l188)?;
                    ops::i32_store(vm, 0, l198, 8u32, l197)?;
                    l199 = l198;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l199);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, l17, host)?;
                    'blk_28: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
                        }
                    }
                    l200 = s_i32_0;
                    l201 = 1i32;
                    l202 = l200;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l203 = s_i32_0;
                    ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l203, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l203, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l203, 16u32, l202)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l17, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l203, s_i32_1, host)?;
                    l204 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l205 = s_i32_0;
                    ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                    ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                    l206 = l205;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l207 = s_i32_0;
                    ops::i32_store8(vm, 0, l207, 0u32, l201)?;
                    ops::i32_store(vm, 0, l207, 4u32, l204)?;
                    ops::i32_store(vm, 0, l207, 8u32, l206)?;
                    l208 = l207;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l208);
                } else {
                }
            }
            l209 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l210 = s_i32_0;
            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l211 = l210;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l212 = s_i32_0;
            ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
            ops::i32_store(vm, 0, l212, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l212, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l213 = s_i32_1;
            ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
            ops::i32_store(vm, 0, l213, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l213, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l213, 16u32, 2336936577129475669i64)?;
            ops::i32_store8(vm, 0, l213, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l213, 25u32, 121i32)?;
            ops::i32_store8(vm, 0, l213, 26u32, 112i32)?;
            ops::i32_store8(vm, 0, l213, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l213, 28u32, 32i32)?;
            ops::i32_store8(vm, 0, l213, 29u32, 39i32)?;
            l214 = l213;
            l215 = l17;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l216 = s_i32_1;
            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
            ops::i32_store(vm, 0, l216, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l216, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l216, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l216, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l216, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l216, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l216, 20u32, 32i32)?;
            l217 = l216;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            l218 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l219 = s_i32_1;
            ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
            ops::i32_store(vm, 0, l219, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l219, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l219, 16u32, l214)?;
            ops::i32_store(vm, 0, l219, 20u32, l215)?;
            ops::i32_store(vm, 0, l219, 24u32, l217)?;
            ops::i32_store(vm, 0, l219, 28u32, l218)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l212, l219, host)?;
            l220 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l221 = s_i32_0;
            ops::i32_store8(vm, 0, l221, 0u32, l209)?;
            ops::i32_store(vm, 0, l221, 4u32, l211)?;
            ops::i32_store(vm, 0, l221, 8u32, l220)?;
            l222 = l221;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l222);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l223 = s_i32_1;
    ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
    ops::i32_store(vm, 0, l223, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l223, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l223, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l223, 17u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l223, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i64_eq(l5, 2i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l224 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l224, 0u32)?;
            'blk_31: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l225 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l226 = s_i32_0;
                    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
                    ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
                    l227 = l226;
                    s_i32_0 = ops::i32_load(vm, 0, l224, 8u32)?;
                    l228 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l229 = s_i32_0;
                    ops::i32_store8(vm, 0, l229, 0u32, l225)?;
                    ops::i32_store(vm, 0, l229, 4u32, l227)?;
                    ops::i32_store(vm, 0, l229, 8u32, l228)?;
                    l230 = l229;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l230);
                } else {
                }
            }
            l231 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
            l232 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l233 = s_i32_0;
            ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
            ops::i32_store(vm, 0, l233, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l233, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l233, 16u32, l232)?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l224, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l233, s_i32_1, host)?;
            l234 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l235 = s_i32_0;
            ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
            ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
            l236 = l235;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l237 = s_i32_0;
            ops::i32_store8(vm, 0, l237, 0u32, l231)?;
            ops::i32_store(vm, 0, l237, 4u32, l234)?;
            ops::i32_store(vm, 0, l237, 8u32, l236)?;
            l238 = l237;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l238);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l239 = s_i32_1;
    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
    ops::i32_store(vm, 0, l239, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l239, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l239, 16u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l239, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l240 = s_i32_1;
            ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
            ops::i32_store(vm, 0, l240, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l240, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l240, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l240, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l240, 18u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l240, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                    l241 = s_i32_1;
                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                    ops::i32_store(vm, 0, l241, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l241, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l241, 16u32, 111i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l241, 17u32, 112i32)?;
                    ops::i32_store8(vm, 0, l241, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l241, 19u32, 105i32)?;
                    ops::i32_store8(vm, 0, l241, 20u32, 111i32)?;
                    ops::i32_store8(vm, 0, l241, 21u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l241, host)?;
                    'blk_34: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                            l242 = s_i32_1;
                            ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
                            ops::i32_store(vm, 0, l242, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l242, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l242, 16u32, 114i32)?;
                            ops::i32_store8(vm, 0, l242, 17u32, 101i32)?;
                            ops::i32_store8(vm, 0, l242, 18u32, 115i32)?;
                            ops::i32_store8(vm, 0, l242, 19u32, 117i32)?;
                            ops::i32_store8(vm, 0, l242, 20u32, 108i32)?;
                            ops::i32_store8(vm, 0, l242, 21u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l242, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_35: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l0, 1i64, l5, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_f52a71722c46(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l243 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l243, 0u32)?;
            'blk_36: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l244 = l243;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l244);
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l245 = s_i32_1;
            ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
            ops::i32_store(vm, 0, l245, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l245, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l245, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l245, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                    l246 = s_i32_1;
                    ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
                    ops::i32_store(vm, 0, l246, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l246, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l246, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l246, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l246, 18u32, 102i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l246, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 22usize)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                            l247 = s_i32_1;
                            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                            ops::i32_store(vm, 0, l247, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l247, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l247, 16u32, 111i32)?;
                            ops::i32_store8(vm, 0, l247, 17u32, 112i32)?;
                            ops::i32_store8(vm, 0, l247, 18u32, 116i32)?;
                            ops::i32_store8(vm, 0, l247, 19u32, 105i32)?;
                            ops::i32_store8(vm, 0, l247, 20u32, 111i32)?;
                            ops::i32_store8(vm, 0, l247, 21u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l247, host)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 23usize)?;
                                } else {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 24usize)?;
                                }
                            }
                        }
                    }
                }
            }
            l248 = s_i32_0;
            l249 = 1i32;
            l250 = l248;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l251 = s_i32_0;
            ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
            ops::i32_store(vm, 0, l251, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l251, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l251, 16u32, l250)?;
            s_i32_1 = ops::i32_load(vm, 0, l243, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l251, s_i32_1, host)?;
            l252 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l253 = s_i32_0;
            ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
            ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
            l254 = l253;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l255 = s_i32_0;
            ops::i32_store8(vm, 0, l255, 0u32, l249)?;
            ops::i32_store(vm, 0, l255, 4u32, l252)?;
            ops::i32_store(vm, 0, l255, 8u32, l254)?;
            l256 = l255;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l256);
        } else {
        }
    }
    l257 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l258 = s_i32_0;
    ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
    ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    l259 = l258;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l260 = s_i32_0;
    ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
    ops::i32_store(vm, 0, l260, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l260, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
    l261 = s_i32_1;
    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
    ops::i32_store(vm, 0, l261, 4u32, 35i32)?;
    ops::i32_store(vm, 0, l261, 8u32, 35i32)?;
    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l261, 16u32, 2336936577129475669i64)?;
    ops::i64_store(vm, 0, l261, 24u32, 7236850772719005539i64)?;
    ops::i64_store(vm, 0, l261, 32u32, 8026294580955149344i64)?;
    ops::i64_store(vm, 0, l261, 40u32, 8031153391590994798i64)?;
    ops::i32_store8(vm, 0, l261, 48u32, 114i32)?;
    ops::i32_store8(vm, 0, l261, 49u32, 32i32)?;
    ops::i32_store8(vm, 0, l261, 50u32, 39i32)?;
    l262 = l261;
    l263 = l17;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l264 = s_i32_1;
    ops::i32_store(vm, 0, l264, 0u32, ops::i32_add(l264, 16i32))?;
    ops::i32_store(vm, 0, l264, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l264, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l264, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l264, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l264, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l264, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l264, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l264, 20u32, 32i32)?;
    l265 = l264;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    l266 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l267 = s_i32_1;
    ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
    ops::i32_store(vm, 0, l267, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l267, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l267, 16u32, l262)?;
    ops::i32_store(vm, 0, l267, 20u32, l263)?;
    ops::i32_store(vm, 0, l267, 24u32, l265)?;
    ops::i32_store(vm, 0, l267, 28u32, l266)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l260, l267, host)?;
    l268 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l269 = s_i32_0;
    ops::i32_store8(vm, 0, l269, 0u32, l257)?;
    ops::i32_store(vm, 0, l269, 4u32, l259)?;
    ops::i32_store(vm, 0, l269, 8u32, l268)?;
    l270 = l269;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l270);
    }

    #[inline(never)]
    pub fn f_cb3630b89906(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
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
                    l12 = l2;
                    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                    l13 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l9)?;
                    ops::i32_store(vm, 0, l15, 4u32, l11)?;
                    ops::i32_store(vm, 0, l15, 8u32, l12)?;
                    ops::i64_store(vm, 0, l15, 16u32, l13)?;
                    ops::i32_store(vm, 0, l15, 24u32, l14)?;
                    l16 = l15;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l16);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l6 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    l20 = l2;
                    l21 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 49i32, host)?;
                    l23 = s_i32_1;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l23, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l23, 24u32, 2316884787986704160i64)?;
                    ops::i64_store(vm, 0, l23, 32u32, 7022364301955463540i64)?;
                    ops::i64_store(vm, 0, l23, 40u32, 8386019609746699378i64)?;
                    ops::i32_store8(vm, 0, l23, 48u32, 32i32)?;
                    l24 = l23;
                    s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l2, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
                    l25 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l26 = s_i32_1;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l26, 16u32, l24)?;
                    ops::i32_store(vm, 0, l26, 20u32, l25)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l26, host)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l17)?;
                    ops::i32_store(vm, 0, l28, 4u32, l19)?;
                    ops::i32_store(vm, 0, l28, 8u32, l20)?;
                    ops::i64_store(vm, 0, l28, 16u32, l21)?;
                    ops::i32_store(vm, 0, l28, 24u32, l27)?;
                    l29 = l28;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l29);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l6, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l7, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l3, host)?;
                    l31 = s_i32_0;
                    l32 = 1i32;
                    l33 = l31;
                    l34 = l30;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l6, 1i64, host)?;
                    l35 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l38, 4u32, l33)?;
                    ops::i32_store(vm, 0, l38, 8u32, l34)?;
                    ops::i64_store(vm, 0, l38, 16u32, l35)?;
                    ops::i32_store(vm, 0, l38, 24u32, l37)?;
                    l39 = l38;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l39);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
            l40 = s_i32_3;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 7814625398401037684i64)?;
            ops::i32_store8(vm, 0, l40, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l40, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l40, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l40, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l40, 28u32, 121i32)?;
            ops::i32_store8(vm, 0, l40, 29u32, 112i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l40, 30u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 12usize, l0, l6, l4, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l42);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l7, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l41, 16u32)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l43 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    l45 = l44;
    l46 = l2;
    l47 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l48, 16u32, 7018969289221893717i64)?;
    ops::i32_store8(vm, 0, l48, 24u32, 98i32)?;
    ops::i32_store8(vm, 0, l48, 25u32, 108i32)?;
    ops::i32_store8(vm, 0, l48, 26u32, 101i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l43)?;
    ops::i32_store(vm, 0, l50, 4u32, l45)?;
    ops::i32_store(vm, 0, l50, 8u32, l46)?;
    ops::i64_store(vm, 0, l50, 16u32, l47)?;
    ops::i32_store(vm, 0, l50, 24u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_5ee12175f994_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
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
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l9 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l6)?;
            ops::i32_store(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
    l14 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l18 = s_i32_0;
            l19 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l21, 24u32, 32i32)?;
            l22 = l21;
            l23 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l24, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l24, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l24, 26u32, 70i32)?;
            l25 = l24;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 16u32, l22)?;
            ops::i32_store(vm, 0, l26, 20u32, l23)?;
            ops::i32_store(vm, 0, l26, 24u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l20, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l15)?;
            ops::i32_store(vm, 0, l28, 4u32, l17)?;
            ops::i32_store(vm, 0, l28, 8u32, l18)?;
            ops::i64_store(vm, 0, l28, 16u32, l19)?;
            ops::i32_store(vm, 0, l28, 24u32, l27)?;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l14, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l33 = l32;
            l34 = l30;
            l35 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l37, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l37, 24u32, 32i32)?;
            l38 = l37;
            l39 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l40, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l40, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l40, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l40, 19u32, 32i32)?;
            l41 = l40;
            s_i64_1 = ops::i64_load(vm, 0, l30, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l30, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l42 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l43 = s_i32_1;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l43, 16u32, l38)?;
            ops::i32_store(vm, 0, l43, 20u32, l39)?;
            ops::i32_store(vm, 0, l43, 24u32, l41)?;
            ops::i32_store(vm, 0, l43, 28u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l36, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l31)?;
            ops::i32_store(vm, 0, l45, 4u32, l33)?;
            ops::i32_store(vm, 0, l45, 8u32, l34)?;
            ops::i64_store(vm, 0, l45, 16u32, l35)?;
            ops::i32_store(vm, 0, l45, 24u32, l44)?;
            l46 = l45;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l47, 1i32, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l49 = l0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l14, 1i64, host)?;
            l50 = s_i64_0;
            l51 = l30;
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            vm.deduct_1(host)?;
            l52 = s_i32_0;
            l53 = l2;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t0 = l49;
            let __t1 = l50;
            let __t2 = l51;
            let __t3 = l52;
            let __t4 = l53;
            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 9usize, __t0, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l54, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l54, l47, host)?;
    s_i64_2 = ops::i64_load(vm, 0, l30, 24u32)?;
    s_i64_3 = ops::i64_load(vm, 0, l30, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_0, l2, s_i64_2, s_i64_3, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            l59 = l30;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l14, 1i64, host)?;
            l60 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l62 = s_i32_0;
            ops::i32_store8(vm, 0, l62, 0u32, l56)?;
            ops::i32_store(vm, 0, l62, 4u32, l58)?;
            ops::i32_store(vm, 0, l62, 8u32, l59)?;
            ops::i64_store(vm, 0, l62, 16u32, l60)?;
            ops::i32_store(vm, 0, l62, 24u32, l61)?;
            l63 = l62;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
        } else {
        }
    }
    l64 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
    l65 = s_i32_0;
    l66 = l30;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l14, 1i64, host)?;
    l67 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l70 = s_i32_0;
    ops::i32_store8(vm, 0, l70, 0u32, l64)?;
    ops::i32_store(vm, 0, l70, 4u32, l65)?;
    ops::i32_store(vm, 0, l70, 8u32, l66)?;
    ops::i64_store(vm, 0, l70, 16u32, l67)?;
    ops::i32_store(vm, 0, l70, 24u32, l69)?;
    l71 = l70;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l71));
    }

    #[inline(never)]
    pub fn f_5ee12175f994(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5ee12175f994_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_df91b7bee529(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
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
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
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
            s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
            l9 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l6)?;
            ops::i32_store(vm, 0, l11, 4u32, l8)?;
            ops::i64_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 16u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l12);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
    l13 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l19, 24u32, 32i32)?;
            l20 = l19;
            l21 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l22, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l22, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l22, 26u32, 70i32)?;
            l23 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l24, 16u32, l20)?;
            ops::i32_store(vm, 0, l24, 20u32, l21)?;
            ops::i32_store(vm, 0, l24, 24u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l18, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l14)?;
            ops::i32_store(vm, 0, l26, 4u32, l16)?;
            ops::i64_store(vm, 0, l26, 8u32, l17)?;
            ops::i32_store(vm, 0, l26, 16u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l13, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l34, 24u32, 32i32)?;
            l35 = l34;
            l36 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l37, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l37, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l37, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l37, 19u32, 32i32)?;
            l38 = l37;
            s_i64_1 = ops::i64_load(vm, 0, l28, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l28, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l39 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l40, 16u32, l35)?;
            ops::i32_store(vm, 0, l40, 20u32, l36)?;
            ops::i32_store(vm, 0, l40, 24u32, l38)?;
            ops::i32_store(vm, 0, l40, 28u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l33, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l29)?;
            ops::i32_store(vm, 0, l42, 4u32, l31)?;
            ops::i64_store(vm, 0, l42, 8u32, l32)?;
            ops::i32_store(vm, 0, l42, 16u32, l41)?;
            l43 = l42;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l43);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l44, 1i32, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l0, l13, l2, l3, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i64_0 = ops::i64_load(vm, 0, l46, 16u32)?;
                    l50 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l46, 24u32)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l47)?;
                    ops::i32_store(vm, 0, l52, 4u32, l49)?;
                    ops::i64_store(vm, 0, l52, 8u32, l50)?;
                    ops::i32_store(vm, 0, l52, 16u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
            l54 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l46, 16u32)?;
            l55 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_ge_u(l55, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    l59 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 7885074109413599008i64)?;
                    ops::i32_store8(vm, 0, l61, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l61, 33u32, 100i32)?;
                    ops::i32_store8(vm, 0, l61, 34u32, 105i32)?;
                    ops::i32_store8(vm, 0, l61, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l61, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l61, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l61, 38u32, 108i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l62 = s_i32_2;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 2338042707166961785i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 8751655595870811508i64)?;
                    ops::i32_store8(vm, 0, l62, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l62, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l62, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l62, 35u32, 102i32)?;
                    ops::i32_store8(vm, 0, l62, 36u32, 111i32)?;
                    ops::i32_store8(vm, 0, l62, 37u32, 114i32)?;
                    ops::i32_store8(vm, 0, l62, 38u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l61, l62, host)?;
                    l63 = s_i32_1;
                    l64 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l65, 16u32, 32i32)?;
                    ops::i32_store8(vm, 0, l65, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l65, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l65, 19u32, 32i32)?;
                    l66 = l65;
                    s_i64_1 = ops::i64_load(vm, 0, l54, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l54, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l67 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l68 = s_i32_1;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l68, 16u32, l63)?;
                    ops::i32_store(vm, 0, l68, 20u32, l64)?;
                    ops::i32_store(vm, 0, l68, 24u32, l66)?;
                    ops::i32_store(vm, 0, l68, 28u32, l67)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l60, l68, host)?;
                    l69 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l56)?;
                    ops::i32_store(vm, 0, l70, 4u32, l58)?;
                    ops::i64_store(vm, 0, l70, 8u32, l59)?;
                    ops::i32_store(vm, 0, l70, 16u32, l69)?;
                    l71 = l70;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l71);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l55, host)?;
            l72 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l72, 24u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l54, 24u32)?;
            'blk_7: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l72, 32u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l54, 40u32)?;
                    'blk_8: {
                        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                                    l73 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l73, 16u32, 58i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l73, host)?;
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
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l74 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    l77 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l79, 24u32, 8391438796423046944i64)?;
                    ops::i32_store8(vm, 0, l79, 32u32, 97i32)?;
                    ops::i32_store8(vm, 0, l79, 33u32, 99i32)?;
                    ops::i32_store8(vm, 0, l79, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l79, 35u32, 101i32)?;
                    ops::i32_store8(vm, 0, l79, 36u32, 100i32)?;
                    ops::i32_store8(vm, 0, l79, 37u32, 32i32)?;
                    ops::i32_store8(vm, 0, l79, 38u32, 105i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l80 = s_i32_2;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l80, 16u32, 7310575200412986733i64)?;
                    ops::i64_store(vm, 0, l80, 24u32, 8243122676036565356i64)?;
                    ops::i32_store8(vm, 0, l80, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l80, 33u32, 116i32)?;
                    ops::i32_store8(vm, 0, l80, 34u32, 117i32)?;
                    ops::i32_store8(vm, 0, l80, 35u32, 112i32)?;
                    ops::i32_store8(vm, 0, l80, 36u32, 108i32)?;
                    ops::i32_store8(vm, 0, l80, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l80, 38u32, 32i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l81 = s_i32_3;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l81, 16u32, 8245921732065524084i64)?;
                    ops::i32_store8(vm, 0, l81, 24u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l80, l81, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l79, s_i32_2, host)?;
                    l82 = s_i32_1;
                    l83 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l84 = s_i32_1;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l84, 16u32, 32i32)?;
                    ops::i32_store8(vm, 0, l84, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l84, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l84, 19u32, 32i32)?;
                    l85 = l84;
                    s_i64_1 = ops::i64_load(vm, 0, l54, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l54, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l86 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l87 = s_i32_1;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l87, 16u32, l82)?;
                    ops::i32_store(vm, 0, l87, 20u32, l83)?;
                    ops::i32_store(vm, 0, l87, 24u32, l85)?;
                    ops::i32_store(vm, 0, l87, 28u32, l86)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l78, l87, host)?;
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store8(vm, 0, l89, 0u32, l74)?;
                    ops::i32_store(vm, 0, l89, 4u32, l76)?;
                    ops::i64_store(vm, 0, l89, 8u32, l77)?;
                    ops::i32_store(vm, 0, l89, 16u32, l88)?;
                    l90 = l89;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l90);
                } else {
                }
            }
            l91 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l92 = s_i32_0;
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l55, 1i64, host)?;
            l93 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l91)?;
            ops::i32_store(vm, 0, l96, 4u32, l92)?;
            ops::i64_store(vm, 0, l96, 8u32, l93)?;
            ops::i32_store(vm, 0, l96, 16u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l97);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l98 = s_i32_1;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l98, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l44, l98, host)?;
    l99 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l100 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            l102 = l101;
            l103 = l13;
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
            ops::i64_store(vm, 0, l105, 24u32, 8387498146749097760i64)?;
            ops::i32_store8(vm, 0, l105, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l105, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l105, 34u32, 32i32)?;
            l106 = l105;
            l107 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l108 = s_i32_1;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l108, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l108, 17u32, 39i32)?;
            l109 = l108;
            l110 = l44;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l111 = s_i32_1;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l111, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l111, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l111, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l111, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l111, 20u32, 32i32)?;
            l112 = l111;
            s_i64_1 = ops::i64_load(vm, 0, l28, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l28, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l113 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l114 = s_i32_1;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 16u32, l106)?;
            ops::i32_store(vm, 0, l114, 20u32, l107)?;
            ops::i32_store(vm, 0, l114, 24u32, l109)?;
            ops::i32_store(vm, 0, l114, 28u32, l110)?;
            ops::i32_store(vm, 0, l114, 32u32, l112)?;
            ops::i32_store(vm, 0, l114, 36u32, l113)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l104, l114, host)?;
            l115 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l116 = s_i32_0;
            ops::i32_store8(vm, 0, l116, 0u32, l100)?;
            ops::i32_store(vm, 0, l116, 4u32, l102)?;
            ops::i64_store(vm, 0, l116, 8u32, l103)?;
            ops::i32_store(vm, 0, l116, 16u32, l115)?;
            l117 = l116;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l117);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l118, 16u32, 47i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l99, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l118, s_i32_1, host)?;
    s_i64_2 = ops::i64_load(vm, 0, l28, 24u32)?;
    s_i64_3 = ops::i64_load(vm, 0, l28, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 15usize, s_i32_0, l2, s_i64_2, s_i64_3, host)?;
    l119 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l119, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l120 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l13, 1i64, host)?;
            l123 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
            l124 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l125 = s_i32_0;
            ops::i32_store8(vm, 0, l125, 0u32, l120)?;
            ops::i32_store(vm, 0, l125, 4u32, l122)?;
            ops::i64_store(vm, 0, l125, 8u32, l123)?;
            ops::i32_store(vm, 0, l125, 16u32, l124)?;
            l126 = l125;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l126);
        } else {
        }
    }
    l127 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l119, 4u32)?;
    l128 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l13, 1i64, host)?;
    l129 = s_i64_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l132 = s_i32_0;
    ops::i32_store8(vm, 0, l132, 0u32, l127)?;
    ops::i32_store(vm, 0, l132, 4u32, l128)?;
    ops::i64_store(vm, 0, l132, 8u32, l129)?;
    ops::i32_store(vm, 0, l132, 16u32, l131)?;
    l133 = l132;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l133);
    }

    #[inline(never)]
    pub fn f_0aeea153f721(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l0, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l7, 2i64) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l14, 32u32, 7306080082322615649i64)?;
            ops::i64_store(vm, 0, l14, 40u32, 2338042659922867310i64)?;
            ops::i32_store8(vm, 0, l14, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l14, 49u32, 116i32)?;
            ops::i32_store8(vm, 0, l14, 50u32, 32i32)?;
            l15 = l14;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l2, l3, host)?;
            l16 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l17, 24u32, 39i32)?;
            l18 = l17;
            l19 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l20, 16u32, 39i32)?;
            l21 = l20;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l22, 16u32, l15)?;
            ops::i32_store(vm, 0, l22, 20u32, l16)?;
            ops::i32_store(vm, 0, l22, 24u32, l18)?;
            ops::i32_store(vm, 0, l22, 28u32, l19)?;
            ops::i32_store(vm, 0, l22, 32u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l8)?;
            ops::i32_store(vm, 0, l24, 4u32, l10)?;
            ops::i32_store(vm, 0, l24, 8u32, l12)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l25);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l7, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l6, s_i64_1, host)?;
    l26 = s_i32_0;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l27 = s_i32_3;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l27, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l27, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l27, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l27, 19u32, 100i32)?;
    ops::i32_store8(vm, 0, l27, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l27, 21u32, 110i32)?;
    ops::i32_store8(vm, 0, l27, 22u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l26, l2, l3, l27, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            l34 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l29)?;
            ops::i32_store(vm, 0, l35, 4u32, l31)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l36);
        } else {
        }
    }
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l7, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l6, 0i64, s_i64_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l1, l2, l3, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l38)?;
            ops::i32_store(vm, 0, l44, 4u32, l40)?;
            ops::i32_store(vm, 0, l44, 8u32, l42)?;
            ops::i32_store(vm, 0, l44, 12u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l45);
        } else {
        }
    }
    l46 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
    l47 = s_i32_0;
    l48 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i32_store8(vm, 0, l51, 0u32, l46)?;
    ops::i32_store(vm, 0, l51, 4u32, l47)?;
    ops::i32_store(vm, 0, l51, 8u32, l48)?;
    ops::i32_store(vm, 0, l51, 12u32, l50)?;
    l52 = l51;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_bacd2b374678(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i32;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 7019251881023990048i64)?;
            ops::i32_store8(vm, 0, l13, 40u32, 116i32)?;
            ops::i32_store8(vm, 0, l13, 41u32, 101i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l14 = s_i32_2;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 8243122676036565356i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 8367799624072000544i64)?;
            ops::i32_store8(vm, 0, l14, 32u32, 121i32)?;
            ops::i32_store8(vm, 0, l14, 33u32, 112i32)?;
            ops::i32_store8(vm, 0, l14, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l14, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l14, 36u32, 97i32)?;
            ops::i32_store8(vm, 0, l14, 37u32, 116i32)?;
            ops::i32_store8(vm, 0, l14, 38u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
            l15 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l2, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l16 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 16u32, l15)?;
            ops::i32_store(vm, 0, l17, 20u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l7)?;
            ops::i32_store(vm, 0, l19, 4u32, l9)?;
            ops::i32_store8(vm, 0, l19, 8u32, l10)?;
            ops::i64_store(vm, 0, l19, 16u32, l11)?;
            ops::i32_store(vm, 0, l19, 24u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
    l21 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l21, 24u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
    'blk_2: {
        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l21, 32u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l2, 40u32)?;
            'blk_3: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = 0i32;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
            l28 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 7307199665625391392i64)?;
            ops::i32_store8(vm, 0, l28, 40u32, 100i32)?;
            ops::i32_store8(vm, 0, l28, 41u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 2337207817099045239i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 7021238698652559479i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 8243122676036560227i64)?;
            ops::i32_store8(vm, 0, l29, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 42u32, 117i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l30 = s_i32_3;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7309475734889000048i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 97i32)?;
            ops::i32_store8(vm, 0, l30, 26u32, 116i32)?;
            ops::i32_store8(vm, 0, l30, 27u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l28, s_i32_2, host)?;
            l31 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l2, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l32 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l33, 16u32, l31)?;
            ops::i32_store(vm, 0, l33, 20u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l33, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l22)?;
            ops::i32_store(vm, 0, l35, 4u32, l24)?;
            ops::i32_store8(vm, 0, l35, 8u32, l25)?;
            ops::i64_store(vm, 0, l35, 16u32, l26)?;
            ops::i32_store(vm, 0, l35, 24u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l36);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l37 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l38, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l37, l38, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l40 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            l43 = 0i32;
            l44 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 53i32, host)?;
            l46 = s_i32_1;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l46, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l46, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l46, 32u32, 8367813887724511520i64)?;
            ops::i64_store(vm, 0, l46, 40u32, 8104636686919299189i64)?;
            ops::i32_store8(vm, 0, l46, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l46, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l46, 50u32, 97i32)?;
            ops::i32_store8(vm, 0, l46, 51u32, 116i32)?;
            ops::i32_store8(vm, 0, l46, 52u32, 32i32)?;
            l47 = l46;
            s_i64_1 = ops::i64_load(vm, 0, l21, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l48 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l49 = s_i32_1;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l49, 24u32, 39i32)?;
            l50 = l49;
            l51 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l52 = s_i32_1;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l52, 16u32, 39i32)?;
            l53 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l54, 16u32, l47)?;
            ops::i32_store(vm, 0, l54, 20u32, l48)?;
            ops::i32_store(vm, 0, l54, 24u32, l50)?;
            ops::i32_store(vm, 0, l54, 28u32, l51)?;
            ops::i32_store(vm, 0, l54, 32u32, l53)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l45, l54, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l40)?;
            ops::i32_store(vm, 0, l56, 4u32, l42)?;
            ops::i32_store8(vm, 0, l56, 8u32, l43)?;
            ops::i64_store(vm, 0, l56, 16u32, l44)?;
            ops::i32_store(vm, 0, l56, 24u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
    l58 = s_i32_0;
    l59 = 0i32;
    'blk_6: {
        if l4 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l60 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l60, 16u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l58, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                    l58 = s_i32_0;
                    l59 = 1i32;
                } else {
                }
            }
        } else {
        }
    }
    'blk_8: {
        if l5 != 0 {
            s_i32_0 = ops::i32_eqz(l59);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            l62 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            l64 = l63;
            l65 = 0i32;
            l66 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l68 = s_i32_1;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l68, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l68, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l68, 32u32, 7594316270550413925i64)?;
            ops::i32_store8(vm, 0, l68, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l68, 41u32, 103i32)?;
            ops::i32_store8(vm, 0, l68, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l68, 43u32, 39i32)?;
            l69 = l68;
            l70 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l71 = s_i32_1;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l71, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l71, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l71, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l71, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l71, 20u32, 32i32)?;
            l72 = l71;
            s_i64_1 = ops::i64_load(vm, 0, l21, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l73 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l74, 16u32, l69)?;
            ops::i32_store(vm, 0, l74, 20u32, l70)?;
            ops::i32_store(vm, 0, l74, 24u32, l72)?;
            ops::i32_store(vm, 0, l74, 28u32, l73)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l67, l74, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l62)?;
            ops::i32_store(vm, 0, l76, 4u32, l64)?;
            ops::i32_store8(vm, 0, l76, 8u32, l65)?;
            ops::i64_store(vm, 0, l76, 16u32, l66)?;
            ops::i32_store(vm, 0, l76, 24u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l58, 47i32, host)?;
    vm.deduct_1(host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l79 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            l82 = 0i32;
            l83 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l85 = s_i32_1;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l85, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l85, 24u32, 7594873770396181609i64)?;
            ops::i32_store8(vm, 0, l85, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l85, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l85, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l85, 35u32, 39i32)?;
            l86 = l85;
            l87 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l88 = s_i32_1;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l88, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l88, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l88, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l88, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l88, 20u32, 32i32)?;
            l89 = l88;
            s_i64_1 = ops::i64_load(vm, 0, l21, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l90 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l91 = s_i32_1;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l91, 16u32, l86)?;
            ops::i32_store(vm, 0, l91, 20u32, l87)?;
            ops::i32_store(vm, 0, l91, 24u32, l89)?;
            ops::i32_store(vm, 0, l91, 28u32, l90)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l84, l91, host)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l93 = s_i32_0;
            ops::i32_store8(vm, 0, l93, 0u32, l79)?;
            ops::i32_store(vm, 0, l93, 4u32, l81)?;
            ops::i32_store8(vm, 0, l93, 8u32, l82)?;
            ops::i64_store(vm, 0, l93, 16u32, l83)?;
            ops::i32_store(vm, 0, l93, 24u32, l92)?;
            l94 = l93;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l94);
        } else {
        }
    }
    'blk_11: {
        if l3 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l21, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l58, s_i64_1, s_i64_2, 0i32, host)?;
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l21, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l95 = s_i32_3;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l95, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l95, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l95, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l95, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l95, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l95, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l95, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l58, s_i64_1, s_i64_2, l95, host)?;
        }
    }
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
    'blk_12: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l97 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l99 = l98;
            l100 = 0i32;
            l101 = l1;
            l102 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l103 = s_i32_0;
            ops::i32_store8(vm, 0, l103, 0u32, l97)?;
            ops::i32_store(vm, 0, l103, 4u32, l99)?;
            ops::i32_store8(vm, 0, l103, 8u32, l100)?;
            ops::i64_store(vm, 0, l103, 16u32, l101)?;
            ops::i32_store(vm, 0, l103, 24u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l104);
        } else {
        }
    }
    l105 = 1i32;
    l106 = l58;
    l107 = l59;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l1, 1i64, host)?;
    l108 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    l110 = l109;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l111 = s_i32_0;
    ops::i32_store8(vm, 0, l111, 0u32, l105)?;
    ops::i32_store(vm, 0, l111, 4u32, l106)?;
    ops::i32_store8(vm, 0, l111, 8u32, l107)?;
    ops::i64_store(vm, 0, l111, 16u32, l108)?;
    ops::i32_store(vm, 0, l111, 24u32, l110)?;
    l112 = l111;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l112);
    }

    #[inline(never)]
    pub fn f_4e2a04462a9a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l23: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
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
    let mut l66: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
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
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = 1i64;
            l12 = 1i64;
            s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
            l13 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l6)?;
            ops::i32_store(vm, 0, l15, 4u32, l8)?;
            ops::i32_store(vm, 0, l15, 8u32, l10)?;
            ops::i64_store(vm, 0, l15, 16u32, l11)?;
            ops::i64_store(vm, 0, l15, 24u32, l12)?;
            ops::i64_store(vm, 0, l15, 32u32, l13)?;
            ops::i32_store(vm, 0, l15, 40u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l16);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
    l17 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l17, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = 1i64;
            l24 = 1i64;
            l25 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l27, 24u32, 7939640879475861280i64)?;
            ops::i32_store8(vm, 0, l27, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l27, 33u32, 109i32)?;
            ops::i32_store8(vm, 0, l27, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l27, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l27, 36u32, 32i32)?;
            l28 = l27;
            l29 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l30, 26u32, 70i32)?;
            l31 = l30;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l32, 16u32, l28)?;
            ops::i32_store(vm, 0, l32, 20u32, l29)?;
            ops::i32_store(vm, 0, l32, 24u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l26, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l18)?;
            ops::i32_store(vm, 0, l34, 4u32, l20)?;
            ops::i32_store(vm, 0, l34, 8u32, l22)?;
            ops::i64_store(vm, 0, l34, 16u32, l23)?;
            ops::i64_store(vm, 0, l34, 24u32, l24)?;
            ops::i64_store(vm, 0, l34, 32u32, l25)?;
            ops::i32_store(vm, 0, l34, 40u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l17, host)?;
    l36 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l36, 24u32)?;
    l37 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l36, 32u32)?;
    l38 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            l44 = l37;
            l45 = l38;
            l46 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l48 = s_i32_1;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l48, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l48, 24u32, 7939640879475861280i64)?;
            ops::i32_store8(vm, 0, l48, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l48, 33u32, 109i32)?;
            ops::i32_store8(vm, 0, l48, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l48, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l48, 36u32, 32i32)?;
            l49 = l48;
            l50 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l51 = s_i32_1;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l51, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l51, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l51, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l51, 19u32, 32i32)?;
            l52 = l51;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l37, l38, host)?;
            l53 = s_i32_1;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l54, 16u32, l49)?;
            ops::i32_store(vm, 0, l54, 20u32, l50)?;
            ops::i32_store(vm, 0, l54, 24u32, l52)?;
            ops::i32_store(vm, 0, l54, 28u32, l53)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l47, l54, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l39)?;
            ops::i32_store(vm, 0, l56, 4u32, l41)?;
            ops::i32_store(vm, 0, l56, 8u32, l43)?;
            ops::i64_store(vm, 0, l56, 16u32, l44)?;
            ops::i64_store(vm, 0, l56, 24u32, l45)?;
            ops::i64_store(vm, 0, l56, 32u32, l46)?;
            ops::i32_store(vm, 0, l56, 40u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
    l58 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l58, 1i32, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l0, l17, l2, l3, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    l66 = l37;
                    l67 = l38;
                    s_i64_0 = ops::i64_load(vm, 0, l60, 16u32)?;
                    l68 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 24u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l61)?;
                    ops::i32_store(vm, 0, l70, 4u32, l63)?;
                    ops::i32_store(vm, 0, l70, 8u32, l65)?;
                    ops::i64_store(vm, 0, l70, 16u32, l66)?;
                    ops::i64_store(vm, 0, l70, 24u32, l67)?;
                    ops::i64_store(vm, 0, l70, 32u32, l68)?;
                    ops::i32_store(vm, 0, l70, 40u32, l69)?;
                    l71 = l70;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l71);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l60, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l60, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, s_i64_1, s_i32_2, 0i32, 0i32, 0i32, host)?;
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l73 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    l75 = l74;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l76 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    l78 = l37;
                    l79 = l38;
                    s_i64_0 = ops::i64_load(vm, 0, l72, 16u32)?;
                    l80 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l72, 24u32)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l73)?;
                    ops::i32_store(vm, 0, l82, 4u32, l75)?;
                    ops::i32_store(vm, 0, l82, 8u32, l77)?;
                    ops::i64_store(vm, 0, l82, 16u32, l78)?;
                    ops::i64_store(vm, 0, l82, 24u32, l79)?;
                    ops::i64_store(vm, 0, l82, 32u32, l80)?;
                    ops::i32_store(vm, 0, l82, 40u32, l81)?;
                    l83 = l82;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l83);
                } else {
                }
            }
            l84 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
            l86 = s_i32_0;
            l87 = l37;
            l88 = l38;
            s_i64_0 = ops::i64_load(vm, 0, l72, 16u32)?;
            l89 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l92 = s_i32_0;
            ops::i32_store8(vm, 0, l92, 0u32, l84)?;
            ops::i32_store(vm, 0, l92, 4u32, l85)?;
            ops::i32_store(vm, 0, l92, 8u32, l86)?;
            ops::i64_store(vm, 0, l92, 16u32, l87)?;
            ops::i64_store(vm, 0, l92, 24u32, l88)?;
            ops::i64_store(vm, 0, l92, 32u32, l89)?;
            ops::i32_store(vm, 0, l92, 40u32, l91)?;
            l93 = l92;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l93);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 10usize, l58, l2, l37, l38, host)?;
    l94 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l94, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l95 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            l100 = l37;
            l101 = l38;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l17, 1i64, host)?;
            l102 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 12u32)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l95)?;
            ops::i32_store(vm, 0, l104, 4u32, l97)?;
            ops::i32_store(vm, 0, l104, 8u32, l99)?;
            ops::i64_store(vm, 0, l104, 16u32, l100)?;
            ops::i64_store(vm, 0, l104, 24u32, l101)?;
            ops::i64_store(vm, 0, l104, 32u32, l102)?;
            ops::i32_store(vm, 0, l104, 40u32, l103)?;
            l105 = l104;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l105);
        } else {
        }
    }
    l106 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
    l108 = s_i32_0;
    l109 = l37;
    l110 = l38;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l17, 1i64, host)?;
    l111 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l114 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l114, 0u32, l106)?;
    ops::i32_store(vm, 0, l114, 4u32, l107)?;
    ops::i32_store(vm, 0, l114, 8u32, l108)?;
    ops::i64_store(vm, 0, l114, 16u32, l109)?;
    ops::i64_store(vm, 0, l114, 24u32, l110)?;
    ops::i64_store(vm, 0, l114, 32u32, l111)?;
    ops::i32_store(vm, 0, l114, 40u32, l113)?;
    l115 = l114;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l115);
    }

    #[inline(never)]
    pub fn f_4dd0f5e005e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l15: i64 = 0i64;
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
    let mut l110: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
            l11 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l6)?;
            ops::i32_store(vm, 0, l13, 4u32, l8)?;
            ops::i32_store(vm, 0, l13, 8u32, l10)?;
            ops::i64_store(vm, 0, l13, 16u32, l11)?;
            ops::i32_store(vm, 0, l13, 24u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 7593667274555616609i64)?;
            ops::i32_store8(vm, 0, l23, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l23, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l23, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l23, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l23, 44u32, 103i32)?;
            ops::i32_store8(vm, 0, l23, 45u32, 32i32)?;
            l24 = l23;
            l25 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l26, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l26, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l26, 26u32, 70i32)?;
            l27 = l26;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 16u32, l24)?;
            ops::i32_store(vm, 0, l28, 20u32, l25)?;
            ops::i32_store(vm, 0, l28, 24u32, l27)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l16)?;
            ops::i32_store(vm, 0, l30, 4u32, l18)?;
            ops::i32_store(vm, 0, l30, 8u32, l20)?;
            ops::i64_store(vm, 0, l30, 16u32, l21)?;
            ops::i32_store(vm, 0, l30, 24u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l15, host)?;
    l32 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l32, 24u32)?;
    l33 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l32, 32u32)?;
    l34 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            l40 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l42, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l42, 32u32, 7593667274555616609i64)?;
            ops::i32_store8(vm, 0, l42, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l42, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l42, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l42, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l42, 44u32, 103i32)?;
            ops::i32_store8(vm, 0, l42, 45u32, 32i32)?;
            l43 = l42;
            l44 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l45, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l45, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l45, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l45, 19u32, 32i32)?;
            l46 = l45;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
            l47 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l48 = s_i32_1;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l48, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l48, 16u32, l43)?;
            ops::i32_store(vm, 0, l48, 20u32, l44)?;
            ops::i32_store(vm, 0, l48, 24u32, l46)?;
            ops::i32_store(vm, 0, l48, 28u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l41, l48, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l50 = s_i32_0;
            ops::i32_store8(vm, 0, l50, 0u32, l35)?;
            ops::i32_store(vm, 0, l50, 4u32, l37)?;
            ops::i32_store(vm, 0, l50, 8u32, l39)?;
            ops::i64_store(vm, 0, l50, 16u32, l40)?;
            ops::i32_store(vm, 0, l50, 24u32, l49)?;
            l51 = l50;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l51);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l52, 1i32, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l0, l15, l2, l3, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l55 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i64_0 = ops::i64_load(vm, 0, l54, 16u32)?;
                    l60 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l54, 24u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l55)?;
                    ops::i32_store(vm, 0, l62, 4u32, l57)?;
                    ops::i32_store(vm, 0, l62, 8u32, l59)?;
                    ops::i64_store(vm, 0, l62, 16u32, l60)?;
                    ops::i32_store(vm, 0, l62, 24u32, l61)?;
                    l63 = l62;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l63);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l54, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l54, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, s_i64_1, s_i32_2, 0i32, 1i32, 1i32, host)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l65 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i64_0 = ops::i64_load(vm, 0, l64, 16u32)?;
                    l70 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 24u32)?;
                    l71 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l65)?;
                    ops::i32_store(vm, 0, l72, 4u32, l67)?;
                    ops::i32_store(vm, 0, l72, 8u32, l69)?;
                    ops::i64_store(vm, 0, l72, 16u32, l70)?;
                    ops::i32_store(vm, 0, l72, 24u32, l71)?;
                    l73 = l72;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l73);
                } else {
                }
            }
            l74 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
            l75 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
            l76 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l64, 16u32)?;
            l77 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l74)?;
            ops::i32_store(vm, 0, l80, 4u32, l75)?;
            ops::i32_store(vm, 0, l80, 8u32, l76)?;
            ops::i64_store(vm, 0, l80, 16u32, l77)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l80, 24u32, l79)?;
            l81 = l80;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l81);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l82 = s_i32_1;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l82, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l82, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l52, l82, host)?;
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l84 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l88 = l87;
            l89 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l91 = s_i32_1;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l91, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l91, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l91, 32u32, 7594316270550413925i64)?;
            ops::i32_store8(vm, 0, l91, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l91, 41u32, 103i32)?;
            ops::i32_store8(vm, 0, l91, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l91, 43u32, 39i32)?;
            l92 = l91;
            l93 = l52;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 2i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l94, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l94, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l94, 17u32, 32i32)?;
            l95 = l94;
            l96 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l97 = s_i32_1;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l97, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l97, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l97, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l97, 19u32, 32i32)?;
            l98 = l97;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
            l99 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l100 = s_i32_1;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 16u32, l92)?;
            ops::i32_store(vm, 0, l100, 20u32, l93)?;
            ops::i32_store(vm, 0, l100, 24u32, l95)?;
            ops::i32_store(vm, 0, l100, 28u32, l96)?;
            ops::i32_store(vm, 0, l100, 32u32, l98)?;
            ops::i32_store(vm, 0, l100, 36u32, l99)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l90, l100, host)?;
            l101 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l102 = s_i32_0;
            ops::i32_store8(vm, 0, l102, 0u32, l84)?;
            ops::i32_store(vm, 0, l102, 4u32, l86)?;
            ops::i32_store(vm, 0, l102, 8u32, l88)?;
            ops::i64_store(vm, 0, l102, 16u32, l89)?;
            ops::i32_store(vm, 0, l102, 24u32, l101)?;
            l103 = l102;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l103);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_0, l2, l33, l34, host)?;
    l104 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l105 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            l109 = l108;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l15, 1i64, host)?;
            l110 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l104, 12u32)?;
            l111 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l112 = s_i32_0;
            ops::i32_store8(vm, 0, l112, 0u32, l105)?;
            ops::i32_store(vm, 0, l112, 4u32, l107)?;
            ops::i32_store(vm, 0, l112, 8u32, l109)?;
            ops::i64_store(vm, 0, l112, 16u32, l110)?;
            ops::i32_store(vm, 0, l112, 24u32, l111)?;
            l113 = l112;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l113);
        } else {
        }
    }
    l114 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
    l115 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l104, 8u32)?;
    l116 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l15, 1i64, host)?;
    l117 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    l119 = l118;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l120 = s_i32_0;
    ops::i32_store8(vm, 0, l120, 0u32, l114)?;
    ops::i32_store(vm, 0, l120, 4u32, l115)?;
    ops::i32_store(vm, 0, l120, 8u32, l116)?;
    ops::i64_store(vm, 0, l120, 16u32, l117)?;
    ops::i32_store(vm, 0, l120, 24u32, l119)?;
    l121 = l120;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l121);
    }

    #[inline(never)]
    pub fn f_f5c4c3f27410(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l15: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
            l11 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l6)?;
            ops::i32_store(vm, 0, l13, 4u32, l8)?;
            ops::i32_store(vm, 0, l13, 8u32, l10)?;
            ops::i64_store(vm, 0, l13, 16u32, l11)?;
            ops::i32_store(vm, 0, l13, 24u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 5789751322986311456i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 2316932053765861189i64)?;
            l24 = l23;
            l25 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l26, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l26, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l26, 26u32, 70i32)?;
            l27 = l26;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l28, 16u32, l24)?;
            ops::i32_store(vm, 0, l28, 20u32, l25)?;
            ops::i32_store(vm, 0, l28, 24u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l16)?;
            ops::i32_store(vm, 0, l30, 4u32, l18)?;
            ops::i32_store(vm, 0, l30, 8u32, l20)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l30, 16u32, l21)?;
            ops::i32_store(vm, 0, l30, 24u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l15, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l40, 32u32, 5789751322986311456i64)?;
            ops::i64_store(vm, 0, l40, 40u32, 2316932053765861189i64)?;
            l41 = l40;
            l42 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l43 = s_i32_1;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l43, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l43, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l43, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l43, 19u32, 32i32)?;
            l44 = l43;
            s_i64_1 = ops::i64_load(vm, 0, l32, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l32, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l45 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l46 = s_i32_1;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l46, 16u32, l41)?;
            ops::i32_store(vm, 0, l46, 20u32, l42)?;
            ops::i32_store(vm, 0, l46, 24u32, l44)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l46, 28u32, l45)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l39, l46, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l33)?;
            ops::i32_store(vm, 0, l48, 4u32, l35)?;
            ops::i32_store(vm, 0, l48, 8u32, l37)?;
            ops::i64_store(vm, 0, l48, 16u32, l38)?;
            ops::i32_store(vm, 0, l48, 24u32, l47)?;
            l49 = l48;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l49);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l50 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l51, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l50, l51, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l53, 47i32, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l55 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    l60 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l62 = s_i32_1;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 2838795405354805024i64)?;
                    ops::i32_store8(vm, 0, l62, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l62, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l62, 34u32, 114i32)?;
                    ops::i32_store8(vm, 0, l62, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l62, 36u32, 39i32)?;
                    ops::i32_store8(vm, 0, l62, 37u32, 84i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l63 = s_i32_2;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 24i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l63, 16u32, 7308604896159551577i64)?;
                    ops::i64_store(vm, 0, l63, 24u32, 7598819853036232743i64)?;
                    ops::i64_store(vm, 0, l63, 32u32, 2338600898498226534i64)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                    l64 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l32, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l32, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l65 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l66, 24u32, 39i32)?;
                    l67 = l66;
                    l68 = l50;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l69, 16u32, 39i32)?;
                    l70 = l69;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l71, 16u32, l64)?;
                    ops::i32_store(vm, 0, l71, 20u32, l65)?;
                    ops::i32_store(vm, 0, l71, 24u32, l67)?;
                    ops::i32_store(vm, 0, l71, 28u32, l68)?;
                    ops::i32_store(vm, 0, l71, 32u32, l70)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l61, l71, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l55)?;
                    ops::i32_store(vm, 0, l73, 4u32, l57)?;
                    ops::i32_store(vm, 0, l73, 8u32, l59)?;
                    ops::i64_store(vm, 0, l73, 16u32, l60)?;
                    ops::i32_store(vm, 0, l73, 24u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l74);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l32, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l32, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l75 = s_i32_3;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l75, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l75, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l75, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l75, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l75, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l53, s_i64_1, s_i64_2, l75, host)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
            'blk_6: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l77 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    l82 = l15;
                    l83 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l77)?;
                    ops::i32_store(vm, 0, l84, 4u32, l79)?;
                    ops::i32_store(vm, 0, l84, 8u32, l81)?;
                    ops::i64_store(vm, 0, l84, 16u32, l82)?;
                    ops::i32_store(vm, 0, l84, 24u32, l83)?;
                    l85 = l84;
                    vm.deduct_1(host)?;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l85);
                } else {
                }
            }
            l86 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l87 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 16u32, l87)?;
            l89 = l88;
            l90 = l53;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l15, 1i64, host)?;
            l91 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l94 = s_i32_0;
            ops::i32_store8(vm, 0, l94, 0u32, l86)?;
            ops::i32_store(vm, 0, l94, 4u32, l89)?;
            ops::i32_store(vm, 0, l94, 8u32, l90)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l94, 16u32, l91)?;
            ops::i32_store(vm, 0, l94, 24u32, l93)?;
            l95 = l94;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l95);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 12usize, l0, l15, l2, l3, host)?;
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l97 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            s_i64_0 = ops::i64_load(vm, 0, l96, 32u32)?;
            l102 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l96, 40u32)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l97)?;
            ops::i32_store(vm, 0, l104, 4u32, l99)?;
            ops::i32_store(vm, 0, l104, 8u32, l101)?;
            ops::i64_store(vm, 0, l104, 16u32, l102)?;
            ops::i32_store(vm, 0, l104, 24u32, l103)?;
            l105 = l104;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l105);
        } else {
        }
    }
    l106 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
    l108 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l96, 32u32)?;
    l109 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l112 = s_i32_0;
    ops::i32_store8(vm, 0, l112, 0u32, l106)?;
    ops::i32_store(vm, 0, l112, 4u32, l107)?;
    ops::i32_store(vm, 0, l112, 8u32, l108)?;
    ops::i64_store(vm, 0, l112, 16u32, l109)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l112, 24u32, l111)?;
    l113 = l112;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l113);
    }

    #[inline(never)]
    pub fn f_e0be71714855(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 47i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 99i32)?;
    ops::i32_store8(vm, 0, l5, 19u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l8 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    l10 = l9;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l8)?;
                    ops::i32_store(vm, 0, l12, 4u32, l10)?;
                    ops::i32_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l13);
                } else {
                }
            }
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l15 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 16u32, l15)?;
            ops::i32_store(vm, 0, l17, 20u32, l16)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, s_i32_1, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l14)?;
            ops::i32_store(vm, 0, l21, 4u32, l18)?;
            ops::i32_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l23, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, 47i32, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l27 = 0i32;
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
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 37i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l31, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l31, 24u32, 2838795405354805024i64)?;
                    ops::i32_store8(vm, 0, l31, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l31, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l31, 34u32, 114i32)?;
                    ops::i32_store8(vm, 0, l31, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l31, 36u32, 39i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l32 = s_i32_2;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l32, 16u32, 8027793038118183983i64)?;
                    ops::i64_store(vm, 0, l32, 24u32, 2827808041278665842i64)?;
                    ops::i32_store8(vm, 0, l32, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l32, 33u32, 97i32)?;
                    ops::i32_store8(vm, 0, l32, 34u32, 116i32)?;
                    ops::i32_store8(vm, 0, l32, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l31, l32, host)?;
                    l33 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l2, l3, host)?;
                    l34 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l35 = s_i32_1;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l35, 24u32, 39i32)?;
                    l36 = l35;
                    l37 = l0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                    l38 = s_i32_1;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l38, 16u32, 39i32)?;
                    l39 = l38;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l40, 16u32, l33)?;
                    ops::i32_store(vm, 0, l40, 20u32, l34)?;
                    ops::i32_store(vm, 0, l40, 24u32, l36)?;
                    ops::i32_store(vm, 0, l40, 28u32, l37)?;
                    ops::i32_store(vm, 0, l40, 32u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l30, l40, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l27)?;
                    ops::i32_store(vm, 0, l42, 4u32, l29)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l43);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l44 = s_i32_3;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l44, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l44, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l44, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l44, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l44, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l44, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l44, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l25, l2, l3, l44, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l46 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l47 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    l49 = l45;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l46)?;
                    ops::i32_store(vm, 0, l50, 4u32, l48)?;
                    ops::i32_store(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l51);
                } else {
                }
            }
            l52 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l53 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            vm.deduct_1(host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l55, 16u32, l53)?;
            ops::i32_store(vm, 0, l55, 20u32, l54)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l25, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l55, s_i32_1, host)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l52)?;
            ops::i32_store(vm, 0, l59, 4u32, l56)?;
            ops::i32_store(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l61, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l61, l0, host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
    l63 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_ge_u(l63, 3i64) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l63, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l62, s_i64_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l64 = s_i32_1;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l64, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l64, 17u32, 99i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l64, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l63, 2i64, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l62, 0i64, s_i64_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l1, l2, l3, host)?;
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l66 = l65;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l66);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l63, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l62, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                    l71 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l68)?;
                    ops::i32_store(vm, 0, l72, 4u32, l70)?;
                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l73);
                } else {
                }
            }
            l74 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l76, 16u32, l75)?;
            s_i32_1 = ops::i32_load(vm, 0, l65, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l76, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            l77 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l74)?;
            ops::i32_store(vm, 0, l80, 4u32, l77)?;
            ops::i32_store(vm, 0, l80, 8u32, l79)?;
            l81 = l80;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l81);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 18usize, l0, l1, l2, l3, host)?;
    vm.deduct_1(host)?;
    l82 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l83 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            l85 = l84;
            s_i32_0 = ops::i32_load(vm, 0, l82, 12u32)?;
            l86 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l87 = s_i32_0;
            ops::i32_store8(vm, 0, l87, 0u32, l83)?;
            ops::i32_store(vm, 0, l87, 4u32, l85)?;
            ops::i32_store(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l88);
        } else {
        }
    }
    l89 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l90 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
    ops::i32_store(vm, 0, l91, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l91, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l91, 16u32, l90)?;
    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l91, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l82, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    l94 = l93;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l95 = s_i32_0;
    ops::i32_store8(vm, 0, l95, 0u32, l89)?;
    ops::i32_store(vm, 0, l95, 4u32, l92)?;
    ops::i32_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_40501469f890(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l0, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l7, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l8, 16u32, 118i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l8, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l16, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l16, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l16, 32u32, 8463496726545265440i64)?;
            ops::i32_store8(vm, 0, l16, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l16, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l16, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l17 = s_i32_2;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 5932740740838815271i64)?;
            ops::i64_store(vm, 0, l17, 24u32, 2316932053765861198i64)?;
            ops::i32_store8(vm, 0, l17, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l17, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l17, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
            l18 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l2, l3, host)?;
            l19 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l20, 24u32, 39i32)?;
            l21 = l20;
            l22 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l23, 16u32, 39i32)?;
            l24 = l23;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 5i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l25, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l25, 16u32, l18)?;
            ops::i32_store(vm, 0, l25, 20u32, l19)?;
            ops::i32_store(vm, 0, l25, 24u32, l21)?;
            ops::i32_store(vm, 0, l25, 28u32, l22)?;
            ops::i32_store(vm, 0, l25, 32u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l9)?;
            ops::i32_store(vm, 0, l27, 4u32, l11)?;
            ops::i32_store(vm, 0, l27, 8u32, l13)?;
            ops::i32_store8(vm, 0, l27, 12u32, l14)?;
            ops::i32_store(vm, 0, l27, 16u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l28);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l7, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, s_i64_1, host)?;
    l29 = s_i32_0;
    l30 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l31 = s_i32_1;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l31, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l31, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
            l29 = s_i32_0;
            l30 = 1i32;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l29, l2, l3, 0i32, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    'blk_4: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            l39 = 0i32;
            l40 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l34)?;
            ops::i32_store(vm, 0, l41, 4u32, l36)?;
            ops::i32_store(vm, 0, l41, 8u32, l38)?;
            ops::i32_store8(vm, 0, l41, 12u32, l39)?;
            ops::i32_store(vm, 0, l41, 16u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l42);
        } else {
        }
    }
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l7, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l6, 1i64, s_i64_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 12usize, s_i32_0, l1, l2, l3, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            l49 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l44)?;
            ops::i32_store(vm, 0, l51, 4u32, l46)?;
            ops::i32_store(vm, 0, l51, 8u32, l48)?;
            ops::i32_store8(vm, 0, l51, 12u32, l49)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l51, 16u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l52);
        } else {
        }
    }
    l53 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
    l54 = s_i32_0;
    l55 = l29;
    l56 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l59 = s_i32_0;
    ops::i32_store8(vm, 0, l59, 0u32, l53)?;
    ops::i32_store(vm, 0, l59, 4u32, l54)?;
    ops::i32_store(vm, 0, l59, 8u32, l55)?;
    ops::i32_store8(vm, 0, l59, 12u32, l56)?;
    ops::i32_store(vm, 0, l59, 16u32, l58)?;
    l60 = l59;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l60);
    }

    #[inline(never)]
    pub fn f_6afa3c6b1496(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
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
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i32;
            l10 = 1i64;
            l11 = 1i64;
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 8463496726545265440i64)?;
            ops::i64_store(vm, 0, l13, 40u32, 4995107121216382322i64)?;
            ops::i64_store(vm, 0, l13, 48u32, 7881701972331615572i64)?;
            ops::i32_store8(vm, 0, l13, 56u32, 101i32)?;
            ops::i32_store8(vm, 0, l13, 57u32, 39i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l4)?;
            ops::i32_store(vm, 0, l15, 4u32, l6)?;
            ops::i32_store(vm, 0, l15, 8u32, l8)?;
            ops::i32_store8(vm, 0, l15, 12u32, l9)?;
            ops::i64_store(vm, 0, l15, 16u32, l10)?;
            ops::i64_store(vm, 0, l15, 24u32, l11)?;
            ops::i64_store(vm, 0, l15, 32u32, l12)?;
            ops::i32_store(vm, 0, l15, 40u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 24u32)?;
    l18 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 32u32)?;
    l19 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = 0i32;
            l26 = l18;
            l27 = l19;
            l28 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l30, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l30, 32u32, 8463496726545265440i64)?;
            ops::i32_store8(vm, 0, l30, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l30, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l31 = s_i32_2;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l31, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 5932740740838815271i64)?;
            ops::i64_store(vm, 0, l31, 24u32, 2316932053765861198i64)?;
            ops::i32_store8(vm, 0, l31, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l31, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l31, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, l31, host)?;
            l32 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l18, l19, host)?;
            l33 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l34, 16u32, l32)?;
            ops::i32_store(vm, 0, l34, 20u32, l33)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l34, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l20)?;
            ops::i32_store(vm, 0, l36, 4u32, l22)?;
            ops::i32_store(vm, 0, l36, 8u32, l24)?;
            ops::i32_store8(vm, 0, l36, 12u32, l25)?;
            ops::i64_store(vm, 0, l36, 16u32, l26)?;
            ops::i64_store(vm, 0, l36, 24u32, l27)?;
            ops::i64_store(vm, 0, l36, 32u32, l28)?;
            ops::i32_store(vm, 0, l36, 40u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l38 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l39 = s_i32_1;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l39, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l39, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l38, l39, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
                    s_i32_3 = ops::i32_load(vm, 0, l41, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i64_1, l17, s_i32_3, l2, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            l45 = l44;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                            l47 = l46;
                            l48 = 0i32;
                            l49 = l18;
                            l50 = l19;
                            s_i64_0 = ops::i64_load(vm, 0, l42, 16u32)?;
                            l51 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l42, 24u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l53 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l53, 0u32, l43)?;
                            ops::i32_store(vm, 0, l53, 4u32, l45)?;
                            ops::i32_store(vm, 0, l53, 8u32, l47)?;
                            ops::i32_store8(vm, 0, l53, 12u32, l48)?;
                            ops::i64_store(vm, 0, l53, 16u32, l49)?;
                            ops::i64_store(vm, 0, l53, 24u32, l50)?;
                            ops::i64_store(vm, 0, l53, 32u32, l51)?;
                            ops::i32_store(vm, 0, l53, 40u32, l52)?;
                            l54 = l53;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l54);
                        } else {
                        }
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l42, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l42, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, s_i64_1, s_i32_2, 1i32, 1i32, 0i32, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l56 = 0i32;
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
                            l61 = 0i32;
                            vm.deduct_1(host)?;
                            l62 = l18;
                            l63 = l19;
                            s_i64_0 = ops::i64_load(vm, 0, l55, 16u32)?;
                            l64 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l55, 24u32)?;
                            l65 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store8(vm, 0, l66, 0u32, l56)?;
                            ops::i32_store(vm, 0, l66, 4u32, l58)?;
                            ops::i32_store(vm, 0, l66, 8u32, l60)?;
                            ops::i32_store8(vm, 0, l66, 12u32, l61)?;
                            ops::i64_store(vm, 0, l66, 16u32, l62)?;
                            ops::i64_store(vm, 0, l66, 24u32, l63)?;
                            ops::i64_store(vm, 0, l66, 32u32, l64)?;
                            ops::i32_store(vm, 0, l66, 40u32, l65)?;
                            l67 = l66;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l67);
                        } else {
                        }
                    }
                    l68 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 8u32)?;
                    l71 = s_i32_0;
                    l72 = l18;
                    l73 = l19;
                    s_i64_0 = ops::i64_load(vm, 0, l55, 16u32)?;
                    l74 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l77 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l77, 0u32, l68)?;
                    ops::i32_store(vm, 0, l77, 4u32, l69)?;
                    ops::i32_store(vm, 0, l77, 8u32, l70)?;
                    ops::i32_store8(vm, 0, l77, 12u32, l71)?;
                    ops::i64_store(vm, 0, l77, 16u32, l72)?;
                    ops::i64_store(vm, 0, l77, 24u32, l73)?;
                    ops::i64_store(vm, 0, l77, 32u32, l74)?;
                    ops::i32_store(vm, 0, l77, 40u32, l76)?;
                    l78 = l77;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l78);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 12usize, l38, l2, l18, l19, host)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            l85 = 0i32;
            l86 = l18;
            l87 = l19;
            l88 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l79, 16u32)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l90 = s_i32_0;
            ops::i32_store8(vm, 0, l90, 0u32, l80)?;
            ops::i32_store(vm, 0, l90, 4u32, l82)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l90, 8u32, l84)?;
            ops::i32_store8(vm, 0, l90, 12u32, l85)?;
            ops::i64_store(vm, 0, l90, 16u32, l86)?;
            ops::i64_store(vm, 0, l90, 24u32, l87)?;
            ops::i64_store(vm, 0, l90, 32u32, l88)?;
            ops::i32_store(vm, 0, l90, 40u32, l89)?;
            l91 = l90;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l91);
        } else {
        }
    }
    l92 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
    l94 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 12u32)?;
    l95 = s_i32_0;
    l96 = l18;
    l97 = l19;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
    l98 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
    l100 = l99;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l101 = s_i32_0;
    ops::i32_store8(vm, 0, l101, 0u32, l92)?;
    ops::i32_store(vm, 0, l101, 4u32, l93)?;
    ops::i32_store(vm, 0, l101, 8u32, l94)?;
    ops::i32_store8(vm, 0, l101, 12u32, l95)?;
    ops::i64_store(vm, 0, l101, 16u32, l96)?;
    ops::i64_store(vm, 0, l101, 24u32, l97)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l101, 32u32, l98)?;
    ops::i32_store(vm, 0, l101, 40u32, l100)?;
    l102 = l101;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l102);
    }

    #[inline(never)]
    pub fn f_ae177782ac1a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
        } else {
        }
    }
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 1i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, 63i32, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, 47i32, host)?;
                    }
                }
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l8 = 0i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_01569baf7cf5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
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
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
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
    let mut l87: i32 = 0i32;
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
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l7, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l7, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = 0i64;
            l13 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l15, 24u32, 6072350091026769696i64)?;
            ops::i64_store(vm, 0, l15, 32u32, 8386019334061707861i64)?;
            ops::i32_store8(vm, 0, l15, 40u32, 32i32)?;
            l16 = l15;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l1, l2, host)?;
            l17 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l18, 24u32, 39i32)?;
            l19 = l18;
            l20 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l21, 16u32, 39i32)?;
            l22 = l21;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 16u32, l16)?;
            ops::i32_store(vm, 0, l23, 20u32, l17)?;
            ops::i32_store(vm, 0, l23, 24u32, l19)?;
            ops::i32_store(vm, 0, l23, 28u32, l20)?;
            ops::i32_store(vm, 0, l23, 32u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l9)?;
            ops::i32_store(vm, 0, l25, 4u32, l11)?;
            ops::i64_store(vm, 0, l25, 8u32, l12)?;
            ops::i64_store(vm, 0, l25, 16u32, l13)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l27 = s_i32_0;
    l28 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    l30 = l29;
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, 0i64, 0i64, host)?;
    l32 = s_i32_0;
    l33 = l1;
    l34 = l2;
    l35 = l2;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
    l36 = s_i32_0;
    ops::i32_store8(vm, 0, l36, 0u32, l27)?;
    ops::i32_store(vm, 0, l36, 4u32, l28)?;
    ops::i32_store(vm, 0, l36, 8u32, l30)?;
    ops::i32_store8(vm, 0, l36, 12u32, l31)?;
    ops::i32_store(vm, 0, l36, 16u32, l32)?;
    ops::i64_store(vm, 0, l36, 24u32, l33)?;
    ops::i64_store(vm, 0, l36, 32u32, l34)?;
    ops::i64_store(vm, 0, l36, 40u32, l35)?;
    l37 = l36;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_3 = ops::i32_load(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, l4, l37, s_i32_3, l5, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = 0i64;
                    s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
                    l44 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 24u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l40)?;
                    ops::i32_store(vm, 0, l46, 4u32, l42)?;
                    ops::i64_store(vm, 0, l46, 8u32, l43)?;
                    ops::i64_store(vm, 0, l46, 16u32, l44)?;
                    ops::i32_store(vm, 0, l46, 24u32, l45)?;
                    l47 = l46;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l47);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l48 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
            l49 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l3, l49, host)?;
                    l50 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l50, 24u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l48, 24u32)?;
                    'blk_5: {
                        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l50, 32u32)?;
                            s_i64_1 = ops::i64_load(vm, 0, l48, 40u32)?;
                            'blk_6: {
                                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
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
                            s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l51, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l52 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                                    l54 = ops::i64_extend_i32_u(s_i32_0);
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l49, 1i64, host)?;
                                    l55 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                    l57 = l56;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store8(vm, 0, l58, 0u32, l52)?;
                                    ops::i32_store(vm, 0, l58, 4u32, l53)?;
                                    ops::i64_store(vm, 0, l58, 8u32, l54)?;
                                    ops::i64_store(vm, 0, l58, 16u32, l55)?;
                                    ops::i32_store(vm, 0, l58, 24u32, l57)?;
                                    l59 = l58;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l59);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                            l60 = s_i32_1;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l60, 16u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l51, l60, host)?;
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l62 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    l64 = l63;
                                    l65 = 0i64;
                                    l66 = l49;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l68 = s_i32_1;
                                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                                    ops::i32_store(vm, 0, l68, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l68, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l68, 16u32, 8223683306486719822i64)?;
                                    ops::i64_store(vm, 0, l68, 24u32, 7214878127937582447i64)?;
                                    ops::i64_store(vm, 0, l68, 32u32, 7598805615169528677i64)?;
                                    ops::i32_store8(vm, 0, l68, 40u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l68, 41u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l68, 42u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l68, 43u32, 39i32)?;
                                    l69 = l68;
                                    l70 = l0;
                                    l71 = l51;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
                                    l72 = s_i32_1;
                                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                                    ops::i32_store(vm, 0, l72, 4u32, 5i32)?;
                                    ops::i32_store(vm, 0, l72, 8u32, 5i32)?;
                                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l72, 16u32, 39i32)?;
                                    ops::i32_store8(vm, 0, l72, 17u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l72, 18u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l72, 19u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l72, 20u32, 32i32)?;
                                    l73 = l72;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l1, l2, host)?;
                                    l74 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
                                    l75 = s_i32_1;
                                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                                    ops::i32_store(vm, 0, l75, 4u32, 27i32)?;
                                    ops::i32_store(vm, 0, l75, 8u32, 27i32)?;
                                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l75, 16u32, 7305437230073736480i64)?;
                                    ops::i64_store(vm, 0, l75, 24u32, 7311709883545579552i64)?;
                                    ops::i64_store(vm, 0, l75, 32u32, 2819368215928840292i64)?;
                                    ops::i32_store8(vm, 0, l75, 40u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l75, 41u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l75, 42u32, 110i32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                                    l76 = s_i32_2;
                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                    ops::i32_store(vm, 0, l76, 4u32, 18i32)?;
                                    ops::i32_store(vm, 0, l76, 8u32, 18i32)?;
                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l76, 16u32, 7598538394094236787i64)?;
                                    ops::i64_store(vm, 0, l76, 24u32, 8028900126902740324i64)?;
                                    ops::i32_store8(vm, 0, l76, 32u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l76, 33u32, 107i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l75, l76, host)?;
                                    l77 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                                    l78 = s_i32_1;
                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                    ops::i32_store(vm, 0, l78, 4u32, 6i32)?;
                                    ops::i32_store(vm, 0, l78, 8u32, 6i32)?;
                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l78, 16u32, l69)?;
                                    ops::i32_store(vm, 0, l78, 20u32, l70)?;
                                    ops::i32_store(vm, 0, l78, 24u32, l71)?;
                                    ops::i32_store(vm, 0, l78, 28u32, l73)?;
                                    ops::i32_store(vm, 0, l78, 32u32, l74)?;
                                    ops::i32_store(vm, 0, l78, 36u32, l77)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l67, l78, host)?;
                                    l79 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i32_store8(vm, 0, l80, 0u32, l62)?;
                                    ops::i32_store(vm, 0, l80, 4u32, l64)?;
                                    ops::i64_store(vm, 0, l80, 8u32, l65)?;
                                    ops::i64_store(vm, 0, l80, 16u32, l66)?;
                                    ops::i32_store(vm, 0, l80, 24u32, l79)?;
                                    l81 = l80;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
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
            l82 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l83 = s_i32_0;
            l84 = 0i64;
            l85 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            l87 = l86;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l88 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l88, 0u32, l82)?;
            ops::i32_store(vm, 0, l88, 4u32, l83)?;
            ops::i64_store(vm, 0, l88, 8u32, l84)?;
            ops::i64_store(vm, 0, l88, 16u32, l85)?;
            ops::i32_store(vm, 0, l88, 24u32, l87)?;
            l89 = l88;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l89);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
    ops::i32_store(vm, 0, l90, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l90, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l90, 16u32, 47i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l90, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l5, l1, l2, host)?;
    l91 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l92 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
            l93 = s_i32_0;
            l94 = 0i64;
            l95 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l98 = s_i32_0;
            ops::i32_store8(vm, 0, l98, 0u32, l92)?;
            ops::i32_store(vm, 0, l98, 4u32, l93)?;
            ops::i64_store(vm, 0, l98, 8u32, l94)?;
            ops::i64_store(vm, 0, l98, 16u32, l95)?;
            ops::i32_store(vm, 0, l98, 24u32, l97)?;
            l99 = l98;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l99);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 15usize, l0, l5, l1, l2, host)?;
    l100 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l101 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            l103 = l102;
            l104 = 0i64;
            l105 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l107 = s_i32_1;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l107, 16u32, 8223683306486719822i64)?;
            ops::i64_store(vm, 0, l107, 24u32, 7214878127937582447i64)?;
            ops::i64_store(vm, 0, l107, 32u32, 7598805615169528677i64)?;
            ops::i32_store8(vm, 0, l107, 40u32, 111i32)?;
            ops::i32_store8(vm, 0, l107, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l107, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l107, 43u32, 39i32)?;
            l108 = l107;
            l109 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l110, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l110, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l110, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l110, 20u32, 32i32)?;
            l111 = l110;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l1, l2, host)?;
            l112 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l113 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l113, 16u32, 7305437230073736480i64)?;
            ops::i64_store(vm, 0, l113, 24u32, 7311709883545579552i64)?;
            ops::i32_store8(vm, 0, l113, 32u32, 100i32)?;
            ops::i32_store8(vm, 0, l113, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l113, 34u32, 119i32)?;
            ops::i32_store8(vm, 0, l113, 35u32, 105i32)?;
            ops::i32_store8(vm, 0, l113, 36u32, 116i32)?;
            ops::i32_store8(vm, 0, l113, 37u32, 104i32)?;
            ops::i32_store8(vm, 0, l113, 38u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l114 = s_i32_2;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l114, 16u32, 2316948572428264231i64)?;
            ops::i64_store(vm, 0, l114, 24u32, 6998705302874058345i64)?;
            ops::i32_store8(vm, 0, l114, 32u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l113, l114, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l115 = s_i32_2;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l115, 16u32, 8586148335183686754i64)?;
            ops::i64_store(vm, 0, l115, 24u32, 8026301980998920562i64)?;
            ops::i32_store8(vm, 0, l115, 32u32, 110i32)?;
            ops::i32_store8(vm, 0, l115, 33u32, 115i32)?;
            ops::i32_store8(vm, 0, l115, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l115, 35u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, l115, host)?;
            l116 = s_i32_1;
            l117 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
            l118 = s_i32_1;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l118, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l118, 17u32, 46i32)?;
            ops::i32_store8(vm, 0, l118, 18u32, 46i32)?;
            ops::i32_store8(vm, 0, l118, 19u32, 46i32)?;
            ops::i32_store8(vm, 0, l118, 20u32, 39i32)?;
            ops::i32_store8(vm, 0, l118, 21u32, 41i32)?;
            l119 = l118;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l120 = s_i32_1;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 16u32, l108)?;
            ops::i32_store(vm, 0, l120, 20u32, l109)?;
            ops::i32_store(vm, 0, l120, 24u32, l111)?;
            ops::i32_store(vm, 0, l120, 28u32, l112)?;
            ops::i32_store(vm, 0, l120, 32u32, l116)?;
            ops::i32_store(vm, 0, l120, 36u32, l117)?;
            ops::i32_store(vm, 0, l120, 40u32, l119)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l106, l120, host)?;
            l121 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l122 = s_i32_0;
            ops::i32_store8(vm, 0, l122, 0u32, l101)?;
            ops::i32_store(vm, 0, l122, 4u32, l103)?;
            ops::i64_store(vm, 0, l122, 8u32, l104)?;
            ops::i64_store(vm, 0, l122, 16u32, l105)?;
            ops::i32_store(vm, 0, l122, 24u32, l121)?;
            l123 = l122;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l123);
        } else {
        }
    }
    l124 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l126 = l125;
    l127 = 0i64;
    l128 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
    l129 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l130 = s_i32_0;
    ops::i32_store8(vm, 0, l130, 0u32, l124)?;
    ops::i32_store(vm, 0, l130, 4u32, l126)?;
    ops::i64_store(vm, 0, l130, 8u32, l127)?;
    ops::i64_store(vm, 0, l130, 16u32, l128)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l130, 24u32, l129)?;
    l131 = l130;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l131);
    }

    #[inline(never)]
    pub fn f_436eef769dd0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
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
            l6 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l7 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            if ops::i32_eqz(ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64)) != 0 {
                break 'blk_3;
            }
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_1), 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, s_i64_1, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, 63i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, 47i32, host)?;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_2 = ops::i32_load(vm, 0, l7, 4u32)?;
                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_2), 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l7, 0i64, s_i64_2, host)?;
                    l7 = s_i32_0;
                } else {
                    break 'blk_3;
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 18i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l11);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l5, 32u32)?;
    s_i64_4 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_i64_i32_ret_i32(vm, c_map, 10usize, l7, s_i64_1, s_i64_2, l0, s_i64_4, l2, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l13 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l0, l1, l2, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_8d832825d3fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = 0i32;
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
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
            ops::i32_store8(vm, 0, l13, 0u32, l7)?;
            ops::i32_store8(vm, 0, l13, 1u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 47i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, s_i32_1, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l17 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_lt_u(l17, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l16, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l18, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l18, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l17, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l16, s_i64_1, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l19, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l19, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l19, 18u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l19, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l20 = 0i32;
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l20)?;
            ops::i32_store8(vm, 0, l26, 1u32, l21)?;
            ops::i32_store(vm, 0, l26, 4u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l16, 1i64, l17, host)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l1, l2, l3, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l29 = 1i32;
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l29)?;
            ops::i32_store8(vm, 0, l34, 1u32, l30)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l35);
        } else {
        }
    }
    l36 = 1i32;
    l37 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l41 = s_i32_0;
    ops::i32_store8(vm, 0, l41, 0u32, l36)?;
    ops::i32_store8(vm, 0, l41, 1u32, l37)?;
    ops::i32_store(vm, 0, l41, 4u32, l38)?;
    ops::i32_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_327a9dc53a25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l8, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l13, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l13, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l13, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l14)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 122i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l18, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l23, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l23, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l23, 18u32, 122i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l23, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            vm.deduct_1(host)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l28 = s_i32_1;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 6i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l28, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l28, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l28, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l28, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l28, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l28, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l28, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l28, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l29 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l33 = s_i32_1;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l33, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l33, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l33, 18u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l33, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l34)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l38, 16u32, 8819566986756781410i64)?;
    ops::i32_store8(vm, 0, l38, 24u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l38, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 83i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 109i32)?;
    ops::i32_store8(vm, 0, l43, 21u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l43, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l44 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l48, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l48, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l48, 18u32, 78i32)?;
    ops::i32_store8(vm, 0, l48, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l48, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l48, 21u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l48, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l49 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l49)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l52);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l53 = s_i32_1;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l53, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l53, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l53, 18u32, 79i32)?;
    ops::i32_store8(vm, 0, l53, 19u32, 107i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l53, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l54 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l54)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l58 = s_i32_1;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l58, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l58, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l58, 18u32, 69i32)?;
    ops::i32_store8(vm, 0, l58, 19u32, 114i32)?;
    ops::i32_store8(vm, 0, l58, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l58, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l59 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l59)?;
            ops::i32_store(vm, 0, l61, 4u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l62);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l63 = s_i32_1;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l63, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l63, 17u32, 121i32)?;
    ops::i32_store8(vm, 0, l63, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l63, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l63, 20u32, 76i32)?;
    ops::i32_store8(vm, 0, l63, 21u32, 101i32)?;
    ops::i32_store8(vm, 0, l63, 22u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l63, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l64 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l66 = s_i32_0;
            ops::i32_store8(vm, 0, l66, 0u32, l64)?;
            ops::i32_store(vm, 0, l66, 4u32, l65)?;
            l67 = l66;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l67);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
    l68 = s_i32_1;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l68, 16u32, 3554867806304887652i64)?;
    ops::i32_store8(vm, 0, l68, 24u32, 50i32)?;
    ops::i32_store8(vm, 0, l68, 25u32, 56i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l68, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l69 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l69)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l72);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
    l73 = s_i32_1;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l73, 16u32, 7885647118465118581i64)?;
    ops::i32_store8(vm, 0, l73, 24u32, 68i32)?;
    ops::i32_store8(vm, 0, l73, 25u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l73, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l74 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l74)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l78 = s_i32_1;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l78, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l78, 16u32, 6011583614208402276i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l78, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l79 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l81 = s_i32_0;
            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
            ops::i32_store(vm, 0, l81, 4u32, l80)?;
            l82 = l81;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l82);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l83 = s_i32_1;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l83, 16u32, 8314564573867951731i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l83, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l84 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l84)?;
            ops::i32_store(vm, 0, l86, 4u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
    l88 = s_i32_1;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 17i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 17i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l88, 16u32, 4860636777438864754i64)?;
    ops::i64_store(vm, 0, l88, 24u32, 8388354980832178273i64)?;
    ops::i32_store8(vm, 0, l88, 32u32, 121i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l88, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l89 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l89)?;
            ops::i32_store(vm, 0, l91, 4u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l92);
        } else {
        }
    }
    l93 = 0i32;
    l94 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l95 = s_i32_0;
    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
    ops::i32_store(vm, 0, l95, 4u32, l94)?;
    l96 = l95;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_c46babfe0ee0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l13, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l13, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l13, 18u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l14)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 118i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l18, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l23, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l23, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l23, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l23, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l24 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l28 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l28, 16u32, 7882797309790351988i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l28, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l29 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l33 = s_i32_1;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l33, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l33, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l33, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l33, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l33, 20u32, 65i32)?;
    ops::i32_store8(vm, 0, l33, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l33, 22u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l33, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l34)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l38 = s_i32_1;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l38, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l38, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l38, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l38, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l38, 20u32, 83i32)?;
    ops::i32_store8(vm, 0, l38, 21u32, 117i32)?;
    ops::i32_store8(vm, 0, l38, 22u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l38, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 77i32)?;
    ops::i32_store8(vm, 0, l43, 21u32, 117i32)?;
    ops::i32_store8(vm, 0, l43, 22u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l43, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l44 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l48, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l48, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l48, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l48, 19u32, 65i32)?;
    ops::i32_store8(vm, 0, l48, 20u32, 110i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l48, 21u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l48, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l49 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l49)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l53 = s_i32_1;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l53, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l53, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l53, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l53, 19u32, 79i32)?;
    ops::i32_store8(vm, 0, l53, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l53, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l54 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l54)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l58 = s_i32_1;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l58, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l58, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l58, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l58, 19u32, 88i32)?;
    ops::i32_store8(vm, 0, l58, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l58, 21u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l58, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l59 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l59)?;
            ops::i32_store(vm, 0, l61, 4u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l62);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l63 = s_i32_1;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l63, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l63, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l63, 18u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l63, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l64 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l66 = s_i32_0;
            ops::i32_store8(vm, 0, l66, 0u32, l64)?;
            ops::i32_store(vm, 0, l66, 4u32, l65)?;
            l67 = l66;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l67);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l68 = s_i32_1;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l68, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l68, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l68, 18u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l68, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l69 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l69)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l72);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l73 = s_i32_1;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l73, 16u32, 114i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l73, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l73, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l73, 19u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l73, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l74 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l74)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l78 = s_i32_1;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l78, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l78, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l78, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l78, 19u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l78, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l79 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l81 = s_i32_0;
            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
            ops::i32_store(vm, 0, l81, 4u32, l80)?;
            l82 = l81;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l82);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l83 = s_i32_1;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l83, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l83, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l83, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l83, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l84 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l84)?;
            ops::i32_store(vm, 0, l86, 4u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l88 = s_i32_1;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l88, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l88, 17u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l88, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l89 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l89)?;
            ops::i32_store(vm, 0, l91, 4u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l92);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l93 = s_i32_1;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l93, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l93, 17u32, 113i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l93, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l94 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l94)?;
            ops::i32_store(vm, 0, l96, 4u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l97);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l98 = s_i32_1;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l98, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l98, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l98, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l99 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
            l100 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l101 = s_i32_0;
            ops::i32_store8(vm, 0, l101, 0u32, l99)?;
            ops::i32_store(vm, 0, l101, 4u32, l100)?;
            l102 = l101;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l102);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l103 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l103, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l103, 17u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l103, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            l104 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
            l105 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l106 = s_i32_0;
            ops::i32_store8(vm, 0, l106, 0u32, l104)?;
            ops::i32_store(vm, 0, l106, 4u32, l105)?;
            l107 = l106;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l107);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l108 = s_i32_1;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l108, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l108, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l108, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            l109 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 22usize)?;
            l110 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l111 = s_i32_0;
            ops::i32_store8(vm, 0, l111, 0u32, l109)?;
            ops::i32_store(vm, 0, l111, 4u32, l110)?;
            l112 = l111;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l112);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l113 = s_i32_1;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l113, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l113, 17u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l113, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            l114 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 23usize)?;
            l115 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l116 = s_i32_0;
            ops::i32_store8(vm, 0, l116, 0u32, l114)?;
            ops::i32_store(vm, 0, l116, 4u32, l115)?;
            l117 = l116;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l117);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l118 = s_i32_1;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l118, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l118, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l118, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l119 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 24usize)?;
            l120 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l121 = s_i32_0;
            ops::i32_store8(vm, 0, l121, 0u32, l119)?;
            ops::i32_store(vm, 0, l121, 4u32, l120)?;
            l122 = l121;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l122);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l123 = s_i32_1;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l123, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l123, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l123, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l123, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            l124 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 25usize)?;
            l125 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l126 = s_i32_0;
            ops::i32_store8(vm, 0, l126, 0u32, l124)?;
            ops::i32_store(vm, 0, l126, 4u32, l125)?;
            l127 = l126;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l127);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l128 = s_i32_1;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l128, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l128, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l128, 18u32, 110i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l128, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l128, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l128, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l128, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l129 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 26usize)?;
            l130 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l131 = s_i32_0;
            ops::i32_store8(vm, 0, l131, 0u32, l129)?;
            ops::i32_store(vm, 0, l131, 4u32, l130)?;
            l132 = l131;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l132);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l133 = s_i32_1;
    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
    ops::i32_store(vm, 0, l133, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l133, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l133, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l133, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l133, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l133, 19u32, 70i32)?;
    ops::i32_store8(vm, 0, l133, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l133, 21u32, 108i32)?;
    ops::i32_store8(vm, 0, l133, 22u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l133, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            l134 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 27usize)?;
            l135 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l136 = s_i32_0;
            ops::i32_store8(vm, 0, l136, 0u32, l134)?;
            ops::i32_store(vm, 0, l136, 4u32, l135)?;
            l137 = l136;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l137);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l138 = s_i32_1;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l138, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l138, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l138, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l138, 19u32, 80i32)?;
    ops::i32_store8(vm, 0, l138, 20u32, 117i32)?;
    ops::i32_store8(vm, 0, l138, 21u32, 115i32)?;
    ops::i32_store8(vm, 0, l138, 22u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l138, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            l139 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 28usize)?;
            l140 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l141 = s_i32_0;
            ops::i32_store8(vm, 0, l141, 0u32, l139)?;
            ops::i32_store(vm, 0, l141, 4u32, l140)?;
            l142 = l141;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l142);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
    l143 = s_i32_1;
    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
    ops::i32_store(vm, 0, l143, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l143, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l143, 16u32, 7954892376729089378i64)?;
    ops::i32_store8(vm, 0, l143, 24u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l143, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            l144 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 29usize)?;
            l145 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l146 = s_i32_0;
            ops::i32_store8(vm, 0, l146, 0u32, l144)?;
            ops::i32_store(vm, 0, l146, 4u32, l145)?;
            l147 = l146;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l147);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l148 = s_i32_1;
    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
    ops::i32_store(vm, 0, l148, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l148, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l148, 16u32, 8236925807318494837i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l148, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            l149 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 30usize)?;
            l150 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l151 = s_i32_0;
            ops::i32_store8(vm, 0, l151, 0u32, l149)?;
            ops::i32_store(vm, 0, l151, 4u32, l150)?;
            l152 = l151;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l152);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l153 = s_i32_1;
    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
    ops::i32_store(vm, 0, l153, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l153, 8u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l153, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l153, 17u32, 107i32)?;
    ops::i32_store8(vm, 0, l153, 18u32, 79i32)?;
    ops::i32_store8(vm, 0, l153, 19u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l153, host)?;
    'blk_31: {
        if s_i32_0 != 0 {
            l154 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 31usize)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l156 = s_i32_0;
            ops::i32_store8(vm, 0, l156, 0u32, l154)?;
            ops::i32_store(vm, 0, l156, 4u32, l155)?;
            l157 = l156;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l157);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l158 = s_i32_1;
    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
    ops::i32_store(vm, 0, l158, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l158, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l158, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l158, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l158, 18u32, 107i32)?;
    ops::i32_store8(vm, 0, l158, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l158, 20u32, 82i32)?;
    ops::i32_store8(vm, 0, l158, 21u32, 97i32)?;
    ops::i32_store8(vm, 0, l158, 22u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l158, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l159 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 32usize)?;
            l160 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l161 = s_i32_0;
            ops::i32_store8(vm, 0, l161, 0u32, l159)?;
            ops::i32_store(vm, 0, l161, 4u32, l160)?;
            l162 = l161;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l162);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l163 = s_i32_1;
    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
    ops::i32_store(vm, 0, l163, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l163, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l163, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l163, 17u32, 120i32)?;
    ops::i32_store8(vm, 0, l163, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l163, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l163, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l163, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l163, 22u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l163, host)?;
    'blk_33: {
        if s_i32_0 != 0 {
            l164 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 33usize)?;
            l165 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l166 = s_i32_0;
            ops::i32_store8(vm, 0, l166, 0u32, l164)?;
            ops::i32_store(vm, 0, l166, 4u32, l165)?;
            l167 = l166;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l167);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l168 = s_i32_1;
    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
    ops::i32_store(vm, 0, l168, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l168, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l168, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l168, 17u32, 109i32)?;
    ops::i32_store8(vm, 0, l168, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l168, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l168, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l168, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l168, 22u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l168, host)?;
    'blk_34: {
        if s_i32_0 != 0 {
            l169 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 34usize)?;
            l170 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l171 = s_i32_0;
            ops::i32_store8(vm, 0, l171, 0u32, l169)?;
            ops::i32_store(vm, 0, l171, 4u32, l170)?;
            l172 = l171;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l172);
        } else {
        }
    }
    l173 = 0i32;
    l174 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l175 = s_i32_0;
    ops::i32_store8(vm, 0, l175, 0u32, l173)?;
    ops::i32_store(vm, 0, l175, 4u32, l174)?;
    l176 = l175;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l176);
    }

    #[inline(never)]
    pub fn f_9750aff44f2b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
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
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l13 = s_i32_0;
                                ops::i32_store8(vm, 0, l13, 0u32, l10)?;
                                ops::i64_store(vm, 0, l13, 8u32, l11)?;
                                ops::i32_store8(vm, 0, l13, 16u32, l12)?;
                                l14 = l13;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l14);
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
    l15 = 0i32;
    l16 = 0i64;
    l17 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
    ops::i64_store(vm, 0, l18, 8u32, l16)?;
    ops::i32_store8(vm, 0, l18, 16u32, l17)?;
    l19 = l18;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_828f164e3907(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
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
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    'blk_1: {
        if ops::i64_ge_u(s_i64_0, l3) != 0 {
            l4 = 0i32;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l9, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l9, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 19u32, 115i32)?;
            ops::i32_store8(vm, 0, l9, 20u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l9, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l15, 16u32, 118i32)?;
            ops::i32_store8(vm, 0, l15, 17u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l15, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l14, 24u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l8, 24u32)?;
                    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l16 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            l17 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l19);
        } else {
        }
    }
    l20 = 0i32;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store8(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_d23c2f7c13e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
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
            s_i64_0 = ops::i64_load(vm, 0, l5, 32u32)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 40u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l6)?;
            ops::i32_store(vm, 0, l12, 4u32, l8)?;
            ops::i64_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l14 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 8i64, host)?;
    l15 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l5, 32u32)?;
    l16 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l16, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l17 = s_i64_0;
    l18 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l16, l14)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l16, host)?;
            l19 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l19, 24u32)?;
            'blk_4: {
                if ops::i64_ne(s_i64_0, l17) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l19, 32u32)?;
                    'blk_5: {
                        if ops::i64_eq(s_i64_0, l15) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l19, 24u32)?;
                            l17 = s_i64_0;
                        } else {
                            break 'blk_2;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l20 = s_i32_2;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7598827592797417071i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 7306071583668331886i64)?;
            ops::i32_store8(vm, 0, l20, 32u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l16, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l22 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    l25 = 0i64;
                    s_i64_0 = ops::i64_load(vm, 0, l21, 32u32)?;
                    l26 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 40u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l22)?;
                    ops::i32_store(vm, 0, l28, 4u32, l24)?;
                    ops::i64_store(vm, 0, l28, 8u32, l25)?;
                    ops::i64_store(vm, 0, l28, 16u32, l26)?;
                    ops::i32_store(vm, 0, l28, 24u32, l27)?;
                    l29 = l28;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l29);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l21, 32u32)?;
            l16 = s_i64_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l16, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l17 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l18, 1i64, host)?;
            l18 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l30 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l31 = s_i32_0;
    l32 = l18;
    l33 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    l35 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l36 = s_i32_0;
    ops::i32_store8(vm, 0, l36, 0u32, l30)?;
    ops::i32_store(vm, 0, l36, 4u32, l31)?;
    ops::i64_store(vm, 0, l36, 8u32, l32)?;
    ops::i64_store(vm, 0, l36, 16u32, l33)?;
    ops::i32_store(vm, 0, l36, 24u32, l35)?;
    l37 = l36;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_63e3d2c7d3fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                                    s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
                                    l12 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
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
                            s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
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
    pub fn f_25787743c724(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l8, 16u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                l9 = s_i32_0;
                                l10 = l0;
                                s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                                l11 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                                l12 = s_i32_0;
                                l13 = 0i32;
                                'blk_6: {
                                    'blk_7: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l13, l12) != 0 {
                                            break 'blk_6;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
                                        l14 = s_i32_0;
                                        'blk_8: {
                                            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    l15 = l1;
                                                    l16 = l2;
                                                    l17 = 0i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                    l18 = s_i32_1;
                                                    ops::i32_store(vm, 0, l18, 0u32, l15)?;
                                                    ops::i64_store(vm, 0, l18, 8u32, l16)?;
                                                    ops::i32_store8(vm, 0, l18, 16u32, l17)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l9, l18, host)?;
                                                } else {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l9, l14, host)?;
                                                }
                                            }
                                        }
                                        l13 = ops::i32_add(l13, 1i32);
                                        continue 'blk_7;
                                        break 'blk_7;
                                    }
                                }
                                l19 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                                l20 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l21 = s_i32_0;
                                ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                l22 = l21;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l23 = s_i32_0;
                                ops::i32_store8(vm, 0, l23, 0u32, l19)?;
                                ops::i32_store(vm, 0, l23, 4u32, l20)?;
                                ops::i32_store(vm, 0, l23, 8u32, l22)?;
                                l24 = l23;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l24);
                            } else {
                            }
                        }
                        s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                        'blk_10: {
                            if ops::i64_ne(s_i64_0, l2) != 0 {
                                l25 = 0i32;
                                l26 = l0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l27 = s_i32_0;
                                ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                                l28 = s_i32_1;
                                ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                ops::i32_store(vm, 0, l28, 4u32, 19i32)?;
                                ops::i32_store(vm, 0, l28, 8u32, 19i32)?;
                                ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l28, 16u32, 8386662845389893443i64)?;
                                ops::i64_store(vm, 0, l28, 24u32, 7021781903231905385i64)?;
                                ops::i32_store8(vm, 0, l28, 32u32, 109i32)?;
                                ops::i32_store8(vm, 0, l28, 33u32, 101i32)?;
                                ops::i32_store8(vm, 0, l28, 34u32, 116i32)?;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 35i32, host)?;
                                l29 = s_i32_2;
                                ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                ops::i32_store(vm, 0, l29, 4u32, 19i32)?;
                                ops::i32_store(vm, 0, l29, 8u32, 19i32)?;
                                ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l29, 16u32, 8389772277102703205i64)?;
                                ops::i64_store(vm, 0, l29, 24u32, 7311153230232118816i64)?;
                                ops::i32_store8(vm, 0, l29, 32u32, 114i32)?;
                                ops::i32_store8(vm, 0, l29, 33u32, 108i32)?;
                                ops::i32_store8(vm, 0, l29, 34u32, 111i32)?;
                                s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                                l30 = s_i32_3;
                                ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                ops::i32_store(vm, 0, l30, 4u32, 14i32)?;
                                ops::i32_store(vm, 0, l30, 8u32, 14i32)?;
                                ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l30, 16u32, 8462107708301337697i64)?;
                                ops::i32_store8(vm, 0, l30, 24u32, 116i32)?;
                                ops::i32_store8(vm, 0, l30, 25u32, 105i32)?;
                                ops::i32_store8(vm, 0, l30, 26u32, 110i32)?;
                                ops::i32_store8(vm, 0, l30, 27u32, 101i32)?;
                                ops::i32_store8(vm, 0, l30, 28u32, 32i32)?;
                                ops::i32_store8(vm, 0, l30, 29u32, 39i32)?;
                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l30, host)?;
                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, s_i32_2, host)?;
                                l31 = s_i32_1;
                                l32 = l1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                l33 = s_i32_1;
                                ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                ops::i32_store(vm, 0, l33, 4u32, 28i32)?;
                                ops::i32_store(vm, 0, l33, 8u32, 28i32)?;
                                ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l33, 16u32, 7237123112266440743i64)?;
                                ops::i64_store(vm, 0, l33, 24u32, 8101803600778718325i64)?;
                                ops::i64_store(vm, 0, l33, 32u32, 7162254444797639269i64)?;
                                ops::i32_store8(vm, 0, l33, 40u32, 116i32)?;
                                ops::i32_store8(vm, 0, l33, 41u32, 101i32)?;
                                ops::i32_store8(vm, 0, l33, 42u32, 100i32)?;
                                ops::i32_store8(vm, 0, l33, 43u32, 32i32)?;
                                l34 = l33;
                                vm.deduct_1(host)?;
                                s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_1, host)?;
                                l35 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                                l36 = s_i32_1;
                                ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                                ops::i32_store(vm, 0, l36, 4u32, 21i32)?;
                                ops::i32_store(vm, 0, l36, 8u32, 21i32)?;
                                ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l36, 16u32, 8387230146345660448i64)?;
                                ops::i64_store(vm, 0, l36, 24u32, 7358930347660702309i64)?;
                                ops::i32_store8(vm, 0, l36, 32u32, 111i32)?;
                                ops::i32_store8(vm, 0, l36, 33u32, 117i32)?;
                                ops::i32_store8(vm, 0, l36, 34u32, 110i32)?;
                                ops::i32_store8(vm, 0, l36, 35u32, 100i32)?;
                                ops::i32_store8(vm, 0, l36, 36u32, 32i32)?;
                                l37 = l36;
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l2, host)?;
                                l38 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
                                l39 = s_i32_1;
                                ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                ops::i32_store(vm, 0, l39, 4u32, 6i32)?;
                                ops::i32_store(vm, 0, l39, 8u32, 6i32)?;
                                ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l39, 16u32, l31)?;
                                ops::i32_store(vm, 0, l39, 20u32, l32)?;
                                ops::i32_store(vm, 0, l39, 24u32, l34)?;
                                ops::i32_store(vm, 0, l39, 28u32, l35)?;
                                ops::i32_store(vm, 0, l39, 32u32, l37)?;
                                ops::i32_store(vm, 0, l39, 36u32, l38)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l27, l39, host)?;
                                l40 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store8(vm, 0, l41, 0u32, l25)?;
                                ops::i32_store(vm, 0, l41, 4u32, l26)?;
                                ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                l42 = l41;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l42);
                            } else {
                            }
                        }
                        l43 = 1i32;
                        l44 = l0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l45 = s_i32_0;
                        ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                        ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                        l46 = l45;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                        l47 = s_i32_0;
                        ops::i32_store8(vm, 0, l47, 0u32, l43)?;
                        ops::i32_store(vm, 0, l47, 4u32, l44)?;
                        ops::i32_store(vm, 0, l47, 8u32, l46)?;
                        l48 = l47;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l48);
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l49 = 1i32;
    l50 = l1;
    l51 = l2;
    l52 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l53 = s_i32_1;
    ops::i32_store(vm, 0, l53, 0u32, l50)?;
    ops::i64_store(vm, 0, l53, 8u32, l51)?;
    ops::i32_store8(vm, 0, l53, 16u32, l52)?;
    l54 = l53;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l55 = s_i32_1;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l55, 16u32, l54)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l0, l55, host)?;
    l56 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l59 = s_i32_0;
    ops::i32_store8(vm, 0, l59, 0u32, l49)?;
    ops::i32_store(vm, 0, l59, 4u32, l56)?;
    ops::i32_store(vm, 0, l59, 8u32, l58)?;
    l60 = l59;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l60);
    }

    #[inline(never)]
    pub fn f_ed6d95b4b6fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    l6 = l2;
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
                l11 = l10;
                l12 = 0i64;
                l13 = 1i32;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l14 = s_i32_1;
                ops::i32_store(vm, 0, l14, 0u32, l11)?;
                ops::i64_store(vm, 0, l14, 8u32, l12)?;
                ops::i32_store8(vm, 0, l14, 16u32, l13)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l14, host)?;
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l5, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    l17 = l1;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l17, l16)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l18, 32u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, 1i64);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, 1i64, host)?;
                    l17 = s_i64_0;
                    continue 'blk_5;
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, 1i64, host)?;
                    l17 = s_i64_0;
                    continue 'blk_5;
                } else {
                }
            }
            l19 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l20, 16u32, 112i32)?;
            ops::i32_store8(vm, 0, l20, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l20, 18u32, 98i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l20, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, 1i64, host)?;
                    l19 = s_i64_0;
                    'blk_10: {
                        if ops::i64_lt_u(l19, l16) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l19, host)?;
                            l21 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                                    l22 = s_i32_0;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                    l23 = s_i32_1;
                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l23, 16u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l23, 17u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l23, 18u32, 47i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l22, l23, host)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                            l25 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l25, 47i32, host)?;
                                            l26 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                            'blk_13: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                                                    l27 = s_i32_1;
                                                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                                    ops::i32_store(vm, 0, l27, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l27, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l27, 16u32, 58i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l25, l27, host)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
                                                    l19 = s_i64_0;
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
            'blk_15: {
                if ops::i64_ge_u(l19, l16) != 0 {
                    break 'blk_4;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l19, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l29, 16u32, 118i32)?;
                    ops::i32_store8(vm, 0, l29, 17u32, 47i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l29, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 14usize, l0, l19, 1i64, l3, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l31 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            l33 = l32;
                            s_i32_0 = ops::i32_load(vm, 0, l30, 24u32)?;
                            l34 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l31)?;
                            ops::i32_store(vm, 0, l35, 4u32, l33)?;
                            ops::i32_store(vm, 0, l35, 8u32, l34)?;
                            l36 = l35;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l36);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l30, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 15usize, l15, s_i32_1, s_i64_2, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l38 = l37;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l38);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l15 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l30, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 16usize, l0, s_i64_1, 1i64, l3, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 16u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l40)?;
                            ops::i32_store(vm, 0, l44, 4u32, l42)?;
                            ops::i32_store(vm, 0, l44, 8u32, l43)?;
                            l45 = l44;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l45);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l39, 8u32)?;
                    l17 = s_i64_0;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
                    l17 = s_i64_0;
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l46 = 1i32;
    l47 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l46)?;
    ops::i32_store(vm, 0, l50, 4u32, l47)?;
    ops::i32_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l51);
    }

}
