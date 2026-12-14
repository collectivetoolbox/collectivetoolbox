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
    pub fn f_6cd958f5a37a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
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
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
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
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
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
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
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
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l10, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l10, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l10, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l10, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l10, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l10, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l10, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l10, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7596482257006520690i64)?;
            ops::i32_store8(vm, 0, l11, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l11, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l11, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l11, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l11, 28u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, l11, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7954884667833999648i64)?;
            ops::i32_store8(vm, 0, l12, 24u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l4)?;
            ops::i32_store(vm, 0, l14, 4u32, l9)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l1, l18, host)?;
    l19 = 1114372i64;
    l20 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_1;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l21, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l28, 48u32, 7809649008907480096i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l22)?;
            ops::i32_store(vm, 0, l30, 4u32, l27)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l31);
        } else {
        }
    }
    l32 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_lt_u(ops::i64_add(l1, 4i64), l3) != 0 {
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l32, l35, host)?;
            l36 = 1114374i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l38, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    vm.deduct_1(host)?;
                    l40 = 1114376i64;
                    l41 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l42 = s_i32_1;
                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l42, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l43 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l49, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l49, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l49, 40u32, 7809649008907480096i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l50 = s_i32_1;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l50, 24u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l49, l50, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l43)?;
                    ops::i32_store(vm, 0, l52, 4u32, l48)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l53);
                } else {
                }
            }
            vm.deduct_1(host)?;
            l54 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l55 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
            l56 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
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
            ops::i32_store(vm, 0, l61, 0u32, l54)?;
            ops::i32_store(vm, 0, l61, 4u32, l58)?;
            ops::i32_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l62);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l63 = s_i32_0;
    l64 = l32;
    l65 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l64, l3)) != 0 {
                break 'blk_7;
            }
            l66 = 1114112i64;
            l67 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_2;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l64, l68, host)?;
            l69 = s_i32_0;
            l70 = 1114373i64;
            l71 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_1;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l72, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l64 = ops::i64_add(l64, 1i64);
                    l65 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            l73 = 1116351i64;
            l74 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l75 = s_i32_1;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l75, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l76 = ops::i64_add(l64, 1i64);
                    'blk_11: {
                        if ops::i64_ge_u(l76, l3) != 0 {
                            l77 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            l79 = l78;
                            l80 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l79)?;
                            ops::i64_store(vm, 0, l81, 8u32, l80)?;
                            l82 = l81;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l83, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l83, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l83, 32u32, 8462580829199294752i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l84 = s_i32_1;
                            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                            ops::i32_store(vm, 0, l84, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l84, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l84, 16u32, 6566369654500324463i64)?;
                            ops::i32_store8(vm, 0, l84, 24u32, 115i32)?;
                            ops::i32_store8(vm, 0, l84, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l84, 26u32, 114i32)?;
                            ops::i32_store8(vm, 0, l84, 27u32, 105i32)?;
                            ops::i32_store8(vm, 0, l84, 28u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l83, l84, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                            l85 = s_i32_1;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 10i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 10i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l85, 16u32, 8243122689106009447i64)?;
                            ops::i32_store8(vm, 0, l85, 24u32, 97i32)?;
                            ops::i32_store8(vm, 0, l85, 25u32, 108i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l85, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, l77)?;
                            ops::i32_store(vm, 0, l87, 4u32, l82)?;
                            ops::i32_store(vm, 0, l87, 8u32, l86)?;
                            l88 = l87;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l88);
                        } else {
                        }
                    }
                    l89 = 1114112i64;
                    l90 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l91 = s_i32_2;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l76, l91, host)?;
                    l92 = s_i32_0;
                    l93 = 1114367i64;
                    l94 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l95 = s_i32_1;
                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l92, l95, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            l96 = ops::i64_add(l64, 2i64);
                            'blk_13: {
                                if ops::i64_ge_u(l96, l3) != 0 {
                                    l97 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l98 = s_i32_0;
                                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                                    l99 = l98;
                                    l100 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store(vm, 0, l101, 0u32, l99)?;
                                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                    l102 = l101;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                    ops::i32_store(vm, 0, l103, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l103, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l103, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l103, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l104 = s_i32_1;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l104, 16u32, 6998705354278400869i64)?;
                                    ops::i32_store8(vm, 0, l104, 24u32, 102i32)?;
                                    ops::i32_store8(vm, 0, l104, 25u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l104, 26u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l104, 27u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l104, 28u32, 32i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l103, l104, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l105 = s_i32_1;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l105, 16u32, 2321943373568566084i64)?;
                                    ops::i64_store(vm, 0, l105, 24u32, 7598263560126361193i64)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
                                    l106 = s_i32_2;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 11i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 11i32)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l106, 16u32, 7310584008249534318i64)?;
                                    ops::i32_store8(vm, 0, l106, 24u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l106, 25u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l106, 26u32, 108i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l105, l106, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l107 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, l97)?;
                                    ops::i32_store(vm, 0, l108, 4u32, l102)?;
                                    ops::i32_store(vm, 0, l108, 8u32, l107)?;
                                    l109 = l108;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l109);
                                } else {
                                }
                            }
                            l110 = 1114112i64;
                            l111 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l112 = s_i32_3;
                            ops::i64_store(vm, 0, l112, 0u32, l110)?;
                            ops::i64_store(vm, 0, l112, 8u32, l111)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l96, l112, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, s_i32_1, host)?;
                            l64 = ops::i64_add(l96, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, l92, host)?;
                            vm.deduct_1(host)?;
                            l64 = ops::i64_add(l76, 1i64);
                        }
                    }
                } else {
                    l113 = 1114367i64;
                    l114 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l115 = s_i32_1;
                    ops::i64_store(vm, 0, l115, 0u32, l113)?;
                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l115, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l116 = ops::i64_add(l64, 1i64);
                            'blk_15: {
                                if ops::i64_ge_u(l116, l3) != 0 {
                                    l117 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                    l119 = l118;
                                    l120 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i32_store(vm, 0, l121, 0u32, l119)?;
                                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                                    ops::i32_store(vm, 0, l123, 4u32, 24i32)?;
                                    ops::i32_store(vm, 0, l123, 8u32, 24i32)?;
                                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l123, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l123, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l123, 32u32, 7575166106581824357i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l124 = s_i32_1;
                                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                                    ops::i32_store(vm, 0, l124, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l124, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l124, 16u32, 7956016061203816558i64)?;
                                    ops::i32_store8(vm, 0, l124, 24u32, 103i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l123, l124, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l125 = s_i32_1;
                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                    ops::i32_store(vm, 0, l125, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l125, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l125, 16u32, 7021786319683330141i64)?;
                                    ops::i32_store8(vm, 0, l125, 24u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l125, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l126 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l127 = s_i32_0;
                                    ops::i32_store(vm, 0, l127, 0u32, l117)?;
                                    ops::i32_store(vm, 0, l127, 4u32, l122)?;
                                    ops::i32_store(vm, 0, l127, 8u32, l126)?;
                                    l128 = l127;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l128);
                                } else {
                                }
                            }
                            l129 = 1114112i64;
                            l130 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l131 = s_i32_3;
                            ops::i64_store(vm, 0, l131, 0u32, l129)?;
                            ops::i64_store(vm, 0, l131, 8u32, l130)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l116, l131, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, s_i32_1, host)?;
                            l64 = ops::i64_add(l116, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, l69, host)?;
                            l64 = ops::i64_add(l64, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    vm.deduct_1(host)?;
    'blk_16: {
        if ops::i32_eqz(l65) != 0 {
            l132 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            l134 = l133;
            l135 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, l134)?;
            ops::i64_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l138, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l138, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l138, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l138, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l138, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l138, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l138, host)?;
            l139 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, l132)?;
            ops::i32_store(vm, 0, l140, 4u32, l137)?;
            ops::i32_store(vm, 0, l140, 8u32, l139)?;
            l141 = l140;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l141);
        } else {
        }
    }
    l142 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l63, host)?;
    l143 = s_i32_0;
    l144 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l143)?;
    ops::i64_store(vm, 0, l145, 8u32, l144)?;
    l146 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
    l148 = l147;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l149 = s_i32_0;
    ops::i32_store(vm, 0, l149, 0u32, l142)?;
    ops::i32_store(vm, 0, l149, 4u32, l146)?;
    ops::i32_store(vm, 0, l149, 8u32, l148)?;
    l150 = l149;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l150);
    }

    #[inline(never)]
    pub fn f_faebe3f3a54b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 2i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l7 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l2)) != 0 {
                break 'blk_3;
            }
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l12 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l12, 255i32) != 0 {
                    l8 = ops::i64_add(l8, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l8, l2) != 0 {
                            l13 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l13);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l12, 261i32) != 0 {
                            l14 = ops::i64_eq(ops::i64_add(l8, 1i64), l2);
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l14);
                        } else {
                            l8 = ops::i64_add(l8, 1i64);
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l15 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_71640988240d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 5i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l7 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l11 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_2;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 2i64, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 280i32) != 0 {
            l15 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 3i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l16, l2)) != 0 {
                break 'blk_5;
            }
            l17 = 1114112i64;
            l18 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_2;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l19, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l20 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l20, 255i32) != 0 {
                    l16 = ops::i64_add(l16, 2i64);
                    'blk_8: {
                        if ops::i64_gt_u(l16, l2) != 0 {
                            l21 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l21);
                        } else {
                        }
                    }
                    continue 'blk_6;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l20, 261i32) != 0 {
                    l22 = ops::i64_eq(ops::i64_add(l16, 1i64), l2);
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l22);
                } else {
                }
            }
            l16 = ops::i64_add(l16, 1i64);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l23 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_9f9d3cf839e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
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
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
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
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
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
    let mut l103: i64 = 0i64;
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
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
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
    l19 = 1114753i64;
    l20 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_1;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l21, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = 1i32;
            l23 = 0i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l22)?;
            ops::i32_store(vm, 0, l32, 4u32, l29)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l33);
        } else {
        }
    }
    l34 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l34, l3) != 0 {
            l35 = 2i32;
            l36 = 0i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l43, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l43, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l43, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l43, 48u32, 8387498147775930738i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l44 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l44, 24u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l43, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l35)?;
            ops::i32_store(vm, 0, l46, 4u32, l42)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l47);
        } else {
        }
    }
    l48 = 1114112i64;
    l49 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_2;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l34, l50, host)?;
    l51 = s_i32_0;
    l53 = 0i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    l52 = l55;
    l56 = ops::i64_add(l34, 1i64);
    l57 = 1114367i64;
    l58 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l59 = s_i32_1;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l59, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l60 = 1116351i64;
            l61 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_1;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l62, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l63 = ops::i64_add(l34, 1i64);
            'blk_6: {
                if ops::i64_ge_u(l63, l3) != 0 {
                    l64 = 2i32;
                    l65 = 0i64;
                    vm.deduct_1(host)?;
                    l66 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    l69 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l72, 32u32, 2336646327311561327i64)?;
                    ops::i32_store8(vm, 0, l72, 40u32, 113i32)?;
                    ops::i32_store8(vm, 0, l72, 41u32, 117i32)?;
                    ops::i32_store8(vm, 0, l72, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l72, 43u32, 116i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l73 = s_i32_1;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 2333783937990074469i64)?;
                    ops::i32_store8(vm, 0, l73, 24u32, 54i32)?;
                    ops::i32_store8(vm, 0, l73, 25u32, 52i32)?;
                    ops::i32_store8(vm, 0, l73, 26u32, 49i32)?;
                    ops::i32_store8(vm, 0, l73, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l73, 28u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l72, l73, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 8242558622331006569i64)?;
                    ops::i32_store8(vm, 0, l74, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l74, 25u32, 112i32)?;
                    ops::i32_store8(vm, 0, l74, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l74, 28u32, 111i32)?;
                    ops::i32_store8(vm, 0, l74, 29u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l74, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, l64)?;
                    ops::i32_store(vm, 0, l76, 4u32, l71)?;
                    ops::i32_store(vm, 0, l76, 8u32, l75)?;
                    l77 = l76;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l77);
                } else {
                }
            }
            l78 = 1114112i64;
            vm.deduct_1(host)?;
            l79 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l80 = s_i32_2;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l63, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l52 = s_i32_0;
            l56 = ops::i64_add(l63, 1i64);
        } else {
            l81 = 1114315i64;
            l82 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_1;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l83, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l84 = 1114728i64;
                    l85 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_1;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l86, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l87 = 2i32;
                    l88 = 0i64;
                    l89 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    l91 = l90;
                    l92 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l91)?;
                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                    ops::i32_store(vm, 0, l95, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l95, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l95, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l95, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l95, 32u32, 8386033933479714916i64)?;
                    ops::i32_store8(vm, 0, l95, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l95, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l95, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l95, 43u32, 99i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l96 = s_i32_1;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l96, 16u32, 7575175955110392864i64)?;
                    ops::i32_store8(vm, 0, l96, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l96, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l96, 26u32, 68i32)?;
                    ops::i32_store8(vm, 0, l96, 27u32, 99i32)?;
                    ops::i32_store8(vm, 0, l96, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l95, l96, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
                    l97 = s_i32_1;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l97, 16u32, 6876549611338675254i64)?;
                    ops::i64_store(vm, 0, l97, 24u32, 8390322045806929252i64)?;
                    ops::i32_store8(vm, 0, l97, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l97, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l97, 34u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l97, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, l87)?;
                    ops::i32_store(vm, 0, l99, 4u32, l94)?;
                    ops::i32_store(vm, 0, l99, 8u32, l98)?;
                    l100 = l99;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l100);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l51, host)?;
            l52 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l52, host)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l101 = 2i32;
            l102 = 0i64;
            l103 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i64_store(vm, 0, l104, 0u32, l102)?;
            ops::i64_store(vm, 0, l104, 8u32, l103)?;
            l105 = l104;
            l106 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l109, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l109, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l109, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l109, 40u32, 8389754633415958644i64)?;
            ops::i32_store8(vm, 0, l109, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l109, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l109, 50u32, 111i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l109, 51u32, 100i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l110, 16u32, 2336920843957379173i64)?;
            ops::i32_store8(vm, 0, l110, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l110, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l110, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l110, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l110, 28u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l109, l110, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l111 = s_i32_1;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l111, 16u32, 7306069423321784369i64)?;
            ops::i64_store(vm, 0, l111, 24u32, 8028075836918883187i64)?;
            ops::i32_store8(vm, 0, l111, 32u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l111, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l112 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l101)?;
            ops::i32_store(vm, 0, l113, 4u32, l108)?;
            ops::i32_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l114);
        } else {
        }
    }
    l115 = 0i32;
    l116 = l52;
    l117 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, l116)?;
    ops::i64_store(vm, 0, l118, 8u32, l117)?;
    l119 = l118;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
    l121 = l120;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l122 = s_i32_0;
    ops::i32_store(vm, 0, l122, 0u32, l115)?;
    ops::i32_store(vm, 0, l122, 4u32, l119)?;
    ops::i32_store(vm, 0, l122, 8u32, l121)?;
    l123 = l122;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l123);
    }

    #[inline(never)]
    pub fn f_624f4c68ca6c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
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
            l6 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    l7 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l7;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_624f4c68ca6c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_624f4c68ca6c_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d92de55d0306(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l2, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l7 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l7, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_eq(l7, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l7, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l7, 2240i32);
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l7, 2217i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_7: {
                if ops::i32_eq(l7, 2223i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2224i32);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_eq(l7, 2230i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l7, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2200i32);
                }
            }
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_fd08228614ed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                'blk_4: {
                    if ops::i32_ne(l7, s_i32_1) != 0 {
                        'blk_5: {
                            if ops::i32_ge_u(l7, 647i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l7, 1928i32);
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
                        l8 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_6d460a63d59d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = ops::i64_add(l1, 1i64);
    l7 = 1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l9 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(l8, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_ne(l9, s_i32_1);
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
                        if ops::i64_lt_u(l6, l5) != 0 {
                            s_i32_0 = ops::i64_gt_u(l7, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l12, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    l13 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eq(l13, 255i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l13, 2239i32);
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 2i64);
                            'blk_8: {
                                if ops::i64_gt_u(l6, l5) != 0 {
                                    l6 = l5;
                                } else {
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_9: {
                        if ops::i32_eq(l13, l8) != 0 {
                            l7 = ops::i64_add(l7, 1i64);
                        } else {
                            'blk_10: {
                                if ops::i32_eq(l13, l9) != 0 {
                                    l7 = ops::i64_sub(l7, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    l6 = ops::i64_add(l6, 1i64);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l14 = l6;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i64_lt_u(l6, l5) != 0 {
                    s_i32_0 = ops::i64_gt_u(l7, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_11;
            }
            l15 = 1114112i64;
            l16 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_2;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l18, host)?;
            l19 = s_i32_0;
            'blk_14: {
                if ops::i32_eq(l19, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l19, 2239i32);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l6 = ops::i64_add(l6, 2i64);
                    'blk_16: {
                        if ops::i64_gt_u(l6, l5) != 0 {
                            l6 = l5;
                        } else {
                        }
                    }
                    continue 'blk_12;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l2, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l7 = ops::i64_add(l7, 1i64);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l3, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l7 = ops::i64_sub(l7, 1i64);
                        } else {
                        }
                    }
                }
            }
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l20 = l6;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_dc04a807032e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 4i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 559i32) != 0 {
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l2, 2i64), l12, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 560i32) != 0 {
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l2, 1i64), l15, host)?;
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
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_88f44cf4167e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l3 = ops::i64_add(l3, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l3, l2) != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    l4 = 0i32;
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
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l9, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_10;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_12: {
                                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                                    l3 = ops::i64_add(l3, 1i64);
                                    break 'blk_10;
                                } else {
                                }
                            }
                            l3 = ops::i64_add(l3, 1i64);
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l9, 270i32) != 0 {
                    l13 = 1114382i64;
                    l14 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_2;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = 1114383i64;
                    l17 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_3;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l15, l18, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l9, 260i32) != 0 {
                    l19 = 1114372i64;
                    l20 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l21 = s_i32_2;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = 1114373i64;
                    l23 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_3;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l21, l24, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_15: {
                if ops::i32_ne(l9, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, 0i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l25 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l25);
                        } else {
                        }
                    }
                    l4 = ops::i32_eq(l9, 6i32);
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l8, host)?;
            l26 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_17: {
                if ops::i32_ne(l26, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, l4, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l27);
                } else {
                }
            }
            l4 = 0i32;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_54ef300c235b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 2i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l7, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l7, 247i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            'blk_4: {
                if ops::i32_eq(l7, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 250i32);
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
    l8 = s_i32_0;
    'blk_6: {
        if ops::i32_eq(l8, 0i32) != 0 {
            l9 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l2)) != 0 {
                break 'blk_7;
            }
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_2;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l13, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l14 = s_i32_0;
            'blk_9: {
                if ops::i32_eq(l14, 255i32) != 0 {
                    l10 = ops::i64_add(l10, 2i64);
                    'blk_10: {
                        if ops::i64_gt_u(l10, l2) != 0 {
                            l15 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l15);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eq(l14, l8) != 0 {
                            l16 = ops::i64_eq(ops::i64_add(l10, 1i64), l2);
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l16);
                        } else {
                            l10 = ops::i64_add(l10, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l17 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_342697da796f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 3i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 270i32) != 0 {
            l7 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l2)) != 0 {
                break 'blk_3;
            }
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l12 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l12, 255i32) != 0 {
                    l8 = ops::i64_add(l8, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l8, l2) != 0 {
                            l13 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l13);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l12, 271i32) != 0 {
                            l14 = ops::i64_eq(ops::i64_add(l8, 1i64), l2);
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l14);
                        } else {
                            'blk_8: {
                                if ops::i32_eq(l12, 270i32) != 0 {
                                    l15 = 0i32;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l15);
                                } else {
                                    l8 = ops::i64_add(l8, 1i64);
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
    l16 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_95c123c05a4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = 1114376i64;
            l4 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_1;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l5, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
        } else {
            s_i32_0 = l0;
        }
    }
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l7 = s_i32_0;
    l8 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
                l13 = s_i32_0;
                l14 = 0i64;
                l15 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l16 = s_i32_1;
                ops::i64_store(vm, 0, l16, 0u32, l14)?;
                ops::i64_store(vm, 0, l16, 8u32, l15)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l16, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l17 = 128i64;
                        l18 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l19 = s_i32_1;
                        ops::i64_store(vm, 0, l19, 0u32, l17)?;
                        ops::i64_store(vm, 0, l19, 8u32, l18)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l19, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 1u32)?;
                                l21 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l7, l21, host)?;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 2u32)?;
                                l22 = s_i32_0;
                            }
                        }
                    } else {
                    }
                }
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l7, host)?;
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_13b7391674cd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l2 = s_i32_0;
    l3 = l0;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                l8 = s_i32_0;
                'blk_4: {
                    if ops::i32_eq(l8, 255i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_5: {
                            if ops::i32_eq(l8, 203i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_eq(l8, 204i32);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l9 = 1114367i64;
                        l10 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l11 = s_i32_1;
                        ops::i64_store(vm, 0, l11, 0u32, l9)?;
                        ops::i64_store(vm, 0, l11, 8u32, l10)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l11, host)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_3518150c1b9e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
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
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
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
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 2319414496527074336i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l13, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l13, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l13, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l13, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l13, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l7)?;
            ops::i32_store(vm, 0, l15, 4u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l16);
        } else {
        }
    }
    l17 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l17, l3) != 0 {
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 3328220813058065440i64)?;
            ops::i64_store(vm, 0, l24, 32u32, 2319695971503785006i64)?;
            ops::i64_store(vm, 0, l24, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l24, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l24, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l24, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l24, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l18)?;
            ops::i32_store(vm, 0, l26, 4u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l27);
        } else {
        }
    }
    l28 = 1114112i64;
    l29 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l30 = s_i32_2;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l17, l30, host)?;
    l31 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l31, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            vm.deduct_1(host)?;
            l32 = 1i64;
            l17 = ops::i64_add(l17, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i64_lt_u(l17, l3) != 0 {
                            s_i32_0 = ops::i64_gt_u(l32, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l33 = 1114112i64;
                    l34 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l35 = s_i32_2;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l17, l35, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l36 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eq(l36, 255i32) != 0 {
                            l17 = ops::i64_add(l17, 2i64);
                        } else {
                            'blk_9: {
                                if ops::i32_eq(l36, 262i32) != 0 {
                                    l32 = ops::i64_add(l32, 1i64);
                                } else {
                                    'blk_10: {
                                        if ops::i32_eq(l36, 263i32) != 0 {
                                            l32 = ops::i64_sub(l32, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l17 = ops::i64_add(l17, 1i64);
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_11: {
                if ops::i64_gt_u(l32, 0i64) != 0 {
                    l37 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    l40 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l43, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l43, 24u32, 3328782663499858976i64)?;
                    ops::i64_store(vm, 0, l43, 32u32, 2320257821945578542i64)?;
                    ops::i32_store8(vm, 0, l43, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l43, 41u32, 121i32)?;
                    ops::i32_store8(vm, 0, l43, 42u32, 112i32)?;
                    ops::i32_store8(vm, 0, l43, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l44 = s_i32_1;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 2338042638363879456i64)?;
                    ops::i32_store8(vm, 0, l44, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l44, 26u32, 115i32)?;
                    ops::i32_store8(vm, 0, l44, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 28u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l43, l44, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l45 = s_i32_1;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l45, 16u32, 8389754637776527461i64)?;
                    ops::i32_store8(vm, 0, l45, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l45, 25u32, 102i32)?;
                    ops::i32_store8(vm, 0, l45, 26u32, 105i32)?;
                    ops::i32_store8(vm, 0, l45, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l45, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l45, 29u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l45, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l37)?;
                    ops::i32_store(vm, 0, l47, 4u32, l42)?;
                    ops::i32_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l48);
                } else {
                }
            }
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l31, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l17 = ops::i64_add(l17, 1i64);
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l49 = s_i32_0;
    l50 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l17, l3)) != 0 {
                break 'blk_13;
            }
            l51 = 1114112i64;
            l52 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_2;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l17, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l54, host)?;
            l55 = s_i32_0;
            'blk_15: {
                if ops::i32_eq(l55, 271i32) != 0 {
                    l17 = ops::i64_add(l17, 1i64);
                    l50 = 1i32;
                    break 'blk_13;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l55, 2239i32) != 0 {
                    l56 = ops::i64_add(l17, 1i64);
                    'blk_17: {
                        if ops::i64_ge_u(l56, l3) != 0 {
                            l57 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            l59 = l58;
                            l60 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l63, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l63, 32u32, 2334382385932429600i64)?;
                            ops::i32_store8(vm, 0, l63, 40u32, 91i32)?;
                            ops::i32_store8(vm, 0, l63, 41u32, 105i32)?;
                            ops::i32_store8(vm, 0, l63, 42u32, 100i32)?;
                            ops::i32_store8(vm, 0, l63, 43u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l64 = s_i32_1;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 8i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 8i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l64, 16u32, 6733555896236471406i64)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l63, l64, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l65 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store(vm, 0, l66, 0u32, l57)?;
                            ops::i32_store(vm, 0, l66, 4u32, l62)?;
                            ops::i32_store(vm, 0, l66, 8u32, l65)?;
                            l67 = l66;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l67);
                        } else {
                        }
                    }
                    l68 = 1114112i64;
                    l69 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l70 = s_i32_2;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l56, l70, host)?;
                    l71 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l71, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l72 = ops::i64_add(l17, 2i64);
                            'blk_19: {
                                if ops::i64_ge_u(l72, l3) != 0 {
                                    l73 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                    l75 = l74;
                                    l76 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l77 = s_i32_0;
                                    ops::i32_store(vm, 0, l77, 0u32, l75)?;
                                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                    l78 = l77;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l79, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l79, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l80 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l80, 16u32, 7152877783871678049i64)?;
                                    ops::i32_store8(vm, 0, l80, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l80, 25u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l80, 26u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l80, 27u32, 51i32)?;
                                    ops::i32_store8(vm, 0, l80, 28u32, 57i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l80, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                                    l81 = s_i32_1;
                                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                    ops::i32_store(vm, 0, l81, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l81, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l81, 16u32, 2334382385932429600i64)?;
                                    ops::i64_store(vm, 0, l81, 24u32, 7379557481919572315i64)?;
                                    ops::i32_store8(vm, 0, l81, 32u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l81, 33u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l81, 34u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l81, 35u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l81, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l82 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store(vm, 0, l83, 0u32, l73)?;
                                    ops::i32_store(vm, 0, l83, 4u32, l78)?;
                                    ops::i32_store(vm, 0, l83, 8u32, l82)?;
                                    l84 = l83;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l84);
                                } else {
                                }
                            }
                            l85 = 1114112i64;
                            l86 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l87 = s_i32_3;
                            ops::i64_store(vm, 0, l87, 0u32, l85)?;
                            ops::i64_store(vm, 0, l87, 8u32, l86)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l72, l87, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l49, s_i32_1, host)?;
                            l17 = ops::i64_add(l72, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l49, l71, host)?;
                            l17 = ops::i64_add(l56, 1i64);
                        }
                    }
                } else {
                    'blk_20: {
                        if ops::i32_eq(l55, 255i32) != 0 {
                            l88 = ops::i64_add(l17, 1i64);
                            'blk_21: {
                                if ops::i64_ge_u(l88, l3) != 0 {
                                    l89 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                    l91 = l90;
                                    l92 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store(vm, 0, l93, 0u32, l91)?;
                                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                                    l94 = l93;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                    ops::i32_store(vm, 0, l95, 4u32, 35i32)?;
                                    ops::i32_store(vm, 0, l95, 8u32, 35i32)?;
                                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l95, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l95, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l95, 32u32, 6566359738646490729i64)?;
                                    ops::i64_store(vm, 0, l95, 40u32, 7594873770396181609i64)?;
                                    ops::i32_store8(vm, 0, l95, 48u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l95, 49u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l95, 50u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l95, host)?;
                                    l96 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, l89)?;
                                    ops::i32_store(vm, 0, l97, 4u32, l94)?;
                                    ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                    l98 = l97;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l98);
                                } else {
                                }
                            }
                            l99 = 1114112i64;
                            l100 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l101 = s_i32_3;
                            ops::i64_store(vm, 0, l101, 0u32, l99)?;
                            ops::i64_store(vm, 0, l101, 8u32, l100)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l88, l101, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l49, s_i32_1, host)?;
                            l17 = ops::i64_add(l88, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l49, l54, host)?;
                            l17 = ops::i64_add(l17, 1i64);
                        }
                    }
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
    l102 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l50) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l102, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l103 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            l106 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l109, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l109, 24u32, 8101242494742634596i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l109, 32u32, 3977277031638399348i64)?;
            ops::i64_store(vm, 0, l109, 40u32, 3977277031639297584i64)?;
            ops::i64_store(vm, 0, l109, 48u32, 8389754637776527409i64)?;
            ops::i32_store8(vm, 0, l109, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l109, 57u32, 102i32)?;
            ops::i32_store8(vm, 0, l109, 58u32, 105i32)?;
            ops::i32_store8(vm, 0, l109, 59u32, 101i32)?;
            ops::i32_store8(vm, 0, l109, 60u32, 114i32)?;
            ops::i32_store8(vm, 0, l109, 61u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l109, host)?;
            l110 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, l103)?;
            ops::i32_store(vm, 0, l111, 4u32, l108)?;
            ops::i32_store(vm, 0, l111, 8u32, l110)?;
            l112 = l111;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l112);
        } else {
        }
    }
    l113 = 0i32;
    l114 = l102;
    l115 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, l114)?;
    ops::i64_store(vm, 0, l116, 8u32, l115)?;
    l117 = l116;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    l119 = l118;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, l113)?;
    ops::i32_store(vm, 0, l120, 4u32, l117)?;
    ops::i32_store(vm, 0, l120, 8u32, l119)?;
    l121 = l120;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l121);
    }

    #[inline(never)]
    pub fn f_53aa0d80ca90(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l2, host)?;
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, l5)?;
    ops::i32_store8(vm, 0, l8, 4u32, l6)?;
    ops::i32_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_d57155ace275(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, l0, host)?;
    l5 = 1114315i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l8 = 1114367i64;
            l9 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_1;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l10, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l11 = 1114728i64;
                    l12 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_1;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l13, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l14 = 1116351i64;
                            l15 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l16 = s_i32_1;
                            ops::i64_store(vm, 0, l16, 0u32, l14)?;
                            ops::i64_store(vm, 0, l16, 8u32, l15)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l16, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_5: {
                                        if l2 != 0 {
                                            l17 = 1114712i64;
                                            l18 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l19 = s_i32_1;
                                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l19, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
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
    'blk_6: {
        if s_i32_0 != 0 {
            l20 = 1114367i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l22, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_536d38c99ef0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l5, host)?;
    l6 = s_i32_0;
    l7 = 1114367i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l10 = 1116351i64;
            l11 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_1;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l12, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l13 = ops::i64_add(l1, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l14 = 1114112i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    l18 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    l19 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, l17)?;
                    ops::i32_store8(vm, 0, l20, 4u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l21);
                } else {
                }
            }
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l13, l24, host)?;
            l25 = s_i32_0;
            l26 = 1116351i64;
            l27 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_1;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l28, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l29 = 1114367i64;
                    l30 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l31 = s_i32_1;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l25, l31, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l32 = ops::i64_add(l1, 2i64);
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_6: {
                        if ops::i64_ge_u(l32, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l33 = 1114112i64;
                            l34 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i64_store(vm, 0, l35, 0u32, l33)?;
                            ops::i64_store(vm, 0, l35, 8u32, l34)?;
                            l36 = l35;
                            l37 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                            l38 = ops::i64_extend_i32_u(s_i32_0);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store(vm, 0, l39, 0u32, l36)?;
                            ops::i32_store8(vm, 0, l39, 4u32, l37)?;
                            ops::i64_store(vm, 0, l39, 8u32, l38)?;
                            l40 = l39;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l40);
                        } else {
                        }
                    }
                    l41 = 1114112i64;
                    l42 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l43 = s_i32_2;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l32, l43, host)?;
                    l44 = s_i32_0;
                    l45 = 1i32;
                    l46 = ops::i64_add(l32, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l44)?;
                    ops::i32_store8(vm, 0, l47, 4u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l48);
                } else {
                }
            }
            l49 = l25;
            l50 = 1i32;
            l51 = ops::i64_add(l13, 1i64);
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l49)?;
            ops::i32_store8(vm, 0, l52, 4u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l53);
        } else {
        }
    }
    l54 = l6;
    l55 = 0i32;
    l56 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, l54)?;
    ops::i32_store8(vm, 0, l57, 4u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    l58 = l57;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_4f56e8dba714(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l3, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            l6 = l0;
            l7 = 1i32;
            l8 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 4u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l12, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l12, 18u32, 136i32)?;
            ops::i32_store8(vm, 0, l12, 19u32, 134i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l13 = l0;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 49i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l15, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l15, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l15, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l15, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l15, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l13)?;
                    ops::i32_store8(vm, 0, l17, 4u32, l14)?;
                    ops::i32_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l18);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l11, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l20 = l0;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 49i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l22, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l22, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l22, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l22, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l22, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l22, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l20)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l21)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l26, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l27 = l0;
                    l28 = 0i32;
                    l29 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l31);
                } else {
                }
            }
            l32 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l3, l1, l26, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l34 = s_i32_0;
            vm.memory_copy(0, 0, l34, l32, 12i32, host)?;
            ops::i32_store(vm, 0, l34, 0u32, l33)?;
            l35 = l34;
            l36 = l35;
            l37 = 1i32;
            l38 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l36)?;
            ops::i32_store8(vm, 0, l39, 4u32, l37)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l40);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_c6d70cbef676(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l2)?;
            ops::i32_store8(vm, 0, l9, 4u32, l3)?;
            ops::i32_store(vm, 0, l9, 8u32, l6)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1116051i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    l15 = 1114753i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    l19 = 1114712i64;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 16u32, l14)?;
    ops::i32_store(vm, 0, l23, 20u32, l18)?;
    ops::i32_store(vm, 0, l23, 24u32, l22)?;
    l24 = l23;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l24, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l26 = s_i32_0;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l26)?;
            ops::i32_store8(vm, 0, l31, 4u32, l27)?;
            ops::i32_store(vm, 0, l31, 8u32, l29)?;
            ops::i32_store(vm, 0, l31, 12u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l34 = 1114112i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l33, 0i64, l36, host)?;
            l37 = 1114428i64;
            l38 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_1;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l39, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l40 = s_i32_0;
            l41 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l42 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l40)?;
            ops::i32_store8(vm, 0, l46, 4u32, l41)?;
            ops::i32_store(vm, 0, l46, 8u32, l43)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    'blk_5: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l48 = 1114112i64;
            vm.deduct_1(host)?;
            l49 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_2;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l33, 0i64, l50, host)?;
            l51 = 1114753i64;
            l52 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_1;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l53, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            vm.deduct_1(host)?;
            l54 = s_i32_0;
            l55 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l58, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l58, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l58, 32u32, 7886477448004968505i64)?;
            ops::i64_store(vm, 0, l58, 40u32, 8102931695414243937i64)?;
            ops::i32_store8(vm, 0, l58, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l58, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l58, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l58, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l58, host)?;
            l59 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l54)?;
            ops::i32_store8(vm, 0, l60, 4u32, l55)?;
            ops::i32_store(vm, 0, l60, 8u32, l57)?;
            ops::i32_store(vm, 0, l60, 12u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l61);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l62 = 1114112i64;
    l63 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l64 = s_i32_2;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l33, 1i64, l64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l65 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l66 = s_i32_0;
    l67 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l68 = s_i32_0;
    vm.memory_copy(0, 0, l68, l66, 12i32, host)?;
    ops::i32_store8(vm, 0, l68, 4u32, l67)?;
    l69 = l68;
    l70 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l71 = s_i32_0;
    vm.memory_copy(0, 0, l71, l69, 12i32, host)?;
    ops::i32_store(vm, 0, l71, 8u32, l70)?;
    l72 = l71;
    l73 = l72;
    l74 = 1i32;
    l75 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 16u32, l75)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l73)?;
    ops::i32_store8(vm, 0, l80, 4u32, l74)?;
    ops::i32_store(vm, 0, l80, 8u32, l77)?;
    ops::i32_store(vm, 0, l80, 12u32, l79)?;
    l81 = l80;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_8a93818b885e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 5i64, host)?;
    l3 = s_i32_0;
    l4 = 1116051i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l6, host)?;
    l7 = 1114729i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l10 = s_i32_0;
    l11 = 1114315i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l13, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l14 = 1114367i64;
            l15 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_1;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l16, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l17 = 1114728i64;
                    l18 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_1;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l19, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = 1114367i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l22, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l10, host)?;
    l23 = 1114712i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l25, host)?;
    l26 = 1114730i64;
    l27 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_1;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l28, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l30 = s_i32_0;
            l31 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l30)?;
            ops::i32_store8(vm, 0, l33, 4u32, l31)?;
            ops::i32_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l36 = 1114112i64;
            l37 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_2;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l35, 0i64, l38, host)?;
            l39 = 1114428i64;
            l40 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_1;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l41, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l42 = s_i32_0;
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l42)?;
            ops::i32_store8(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            vm.deduct_1(host)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l35, 0i64, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            l49 = 1114376i64;
            l50 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_1;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l51, host)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l48, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            vm.deduct_1(host)?;
            l52 = s_i32_0;
            l53 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l54, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l54, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l54, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l54, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l54, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l54, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l54, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l54, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l54, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l52)?;
            ops::i32_store8(vm, 0, l56, 4u32, l53)?;
            ops::i32_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    vm.deduct_1(host)?;
    l58 = s_i32_0;
    l59 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
    l60 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, l58)?;
    ops::i32_store8(vm, 0, l61, 4u32, l59)?;
    ops::i32_store(vm, 0, l61, 8u32, l60)?;
    l62 = l61;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l62);
    }

    #[inline(never)]
    pub fn f_3be9314f5aca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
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
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_ge_u(l9, 4096i64) != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l10 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(l9, l10), host)?;
    l11 = s_i32_0;
    l12 = l0;
    l13 = 0i32;
    l14 = 0i32;
    l15 = 0i32;
    l16 = 0i32;
    l17 = 0i32;
    l18 = 0i32;
    l19 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l20 = s_i32_0;
    l21 = 0i32;
    l22 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l22, l9)) != 0 {
                break 'blk_3;
            }
            l23 = 1114112i64;
            l24 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_2;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l22, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l26, host)?;
            l27 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l27, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 2239i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    l28 = ops::i64_add(l22, 1i64);
                    'blk_7: {
                        if ops::i64_lt_u(l28, l9) != 0 {
                            l29 = 1114112i64;
                            l30 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l31 = s_i32_2;
                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l28, l31, host)?;
                            l32 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l32, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l32, host)?;
                            l20 = s_i32_0;
                            l21 = 1i32;
                            l22 = ops::i64_add(l28, 1i64);
                        } else {
                            l20 = l27;
                            l21 = 1i32;
                            l22 = l28;
                        }
                    }
                    'blk_8: {
                        if l15 != 0 {
                            l17 = 1i32;
                        } else {
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_9: {
                if l13 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_10: {
                        if l15 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l18;
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    'blk_12: {
                        if l13 != 0 {
                            s_i32_0 = l14;
                        } else {
                            'blk_13: {
                                if l15 != 0 {
                                    s_i32_0 = 271i32;
                                } else {
                                    s_i32_0 = 261i32;
                                }
                            }
                        }
                    }
                    l33 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l27, l33) != 0 {
                            l13 = 0i32;
                            l15 = 0i32;
                            l16 = 0i32;
                            l17 = 0i32;
                            l18 = 0i32;
                            l19 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                            l20 = l27;
                            l21 = 1i32;
                            l22 = ops::i64_add(l22, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_15: {
                        if l13 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_16: {
                                if l15 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eqz(l19);
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            'blk_18: {
                                if ops::i32_eq(l27, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            'blk_20: {
                                                if ops::i32_eqz(l18) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_21: {
                                                        if ops::i32_eqz(l21) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_22: {
                                                                if ops::i32_ne(l20, 616i32) != 0 {
                                                                    s_i32_0 = ops::i32_ne(l20, 640i32);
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
                    l34 = s_i32_0;
                    'blk_23: {
                        if l34 != 0 {
                            'blk_24: {
                                if l15 != 0 {
                                    'blk_25: {
                                        if ops::i32_eqz(l16) != 0 {
                                            s_i32_0 = ops::i32_eqz(l17);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l35 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l12, l26, l2, l33, l35, host)?;
                            l36 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l37 = l36;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l37);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l36, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, s_i32_1, host)?;
                                    'blk_28: {
                                        if l15 != 0 {
                                            l17 = 1i32;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l20 = s_i32_0;
                                    l21 = 1i32;
                                    l22 = ops::i64_add(l22, 1i64);
                                    continue 'blk_4;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    'blk_29: {
                        if l15 != 0 {
                            l17 = 1i32;
                        } else {
                        }
                    }
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_30: {
                if ops::i32_eq(l27, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 247i32);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    l14 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l27, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 250i32);
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    l14 = 251i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    vm.deduct_1(host)?;
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_34: {
                if ops::i32_eq(l27, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    vm.deduct_1(host)?;
                    l15 = 1i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l1, l22, l9, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l39 = l1;
                            l40 = ops::i64_add(l22, 1i64);
                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                            l41 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l40, l41) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l41, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l42 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l39, l40, l41, host)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                    s_i32_0 = l44;
                                } else {
                                    l45 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store8(vm, 0, l48, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                    s_i32_0 = l48;
                                }
                            }
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                    l50 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, l50, host)?;
                                } else {
                                }
                            }
                            l16 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l20 = s_i32_0;
                            l21 = 1i32;
                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                            l22 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_39: {
                if ops::i32_eq(l27, 260i32) != 0 {
                    l51 = 1114112i64;
                    l52 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_2;
                    ops::i64_store(vm, 0, l53, 0u32, l51)?;
                    ops::i64_store(vm, 0, l53, 8u32, l52)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 1i64), l53, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l54 = s_i32_0;
                    l55 = 1114112i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 2i64), l57, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l58 = s_i32_0;
                    l59 = 1114112i64;
                    l60 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_2;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 3i64), l61, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l62 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    'blk_40: {
                        if ops::i32_eq(l54, 262i32) != 0 {
                            s_i32_0 = ops::i32_eq(l58, 280i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l18 = 1i32;
                            'blk_42: {
                                if ops::i32_eq(l54, 640i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_43: {
                                        if ops::i32_eq(l54, 262i32) != 0 {
                                            'blk_44: {
                                                if ops::i32_eq(l58, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_45: {
                                                        if ops::i32_eq(l58, 310i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l62, 640i32);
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
                            l19 = s_i32_0;
                            'blk_46: {
                                if ops::i32_eqz(l19) != 0 {
                                    s_i32_0 = ops::i32_eq(l54, 262i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l1, l22, l9, host)?;
                                    l63 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                    'blk_48: {
                                        if s_i32_0 != 0 {
                                            l64 = l1;
                                            l65 = ops::i64_add(l22, 1i64);
                                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                                            l66 = s_i64_0;
                                            'blk_49: {
                                                if ops::i64_le_u(l65, l66) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
                                                    s_i32_0 = ops::i64_le_u(l66, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l67 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l64, l65, l66, host)?;
                                                    l68 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l69 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                                    s_i32_0 = l69;
                                                } else {
                                                    l70 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l71 = s_i32_0;
                                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                    l72 = l71;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l73 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l73, 0u32, l70)?;
                                                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                                    s_i32_0 = l73;
                                                }
                                            }
                                            l74 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                                    l75 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, l75, host)?;
                                                } else {
                                                }
                                            }
                                            l20 = 263i32;
                                            l21 = 1i32;
                                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                                            l22 = s_i64_0;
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
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_52: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_53: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l12, l26, l2, l21, l20, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            l77 = l76;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l77);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_55: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l76, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, s_i32_1, host)?;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l20 = s_i32_0;
                            l21 = 1i32;
                            l22 = ops::i64_add(l22, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
            l20 = l27;
            l21 = 1i32;
            l22 = ops::i64_add(l22, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l78 = l12;
    l79 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l11, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, l78)?;
    ops::i32_store8(vm, 0, l81, 4u32, l79)?;
    ops::i32_store(vm, 0, l81, 8u32, l80)?;
    l82 = l81;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_6afc78f65731(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut l95: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l3 = l0;
            l4 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l3)?;
            ops::i32_store8(vm, 0, l9, 4u32, l4)?;
            ops::i32_store(vm, 0, l9, 8u32, l6)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l11 = s_i32_0;
    l12 = 1116051i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l11, l14, host)?;
    l15 = 1114729i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l11, l17, host)?;
    l18 = 1114712i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l11, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l11, l1, host)?;
    l21 = 1114730i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l11, l23, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l25 = s_i32_0;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l25)?;
            ops::i32_store8(vm, 0, l30, 4u32, l26)?;
            ops::i32_store(vm, 0, l30, 8u32, l28)?;
            ops::i32_store(vm, 0, l30, 12u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l33 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_lt_u(l33, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l34 = 1114112i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l32, 0i64, l36, host)?;
            l37 = 1114422i64;
            l38 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_1;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l39, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l40 = 1114112i64;
                    l41 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l42 = s_i32_2;
                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l32, ops::i64_sub(l33, 1i64), l42, host)?;
                    l43 = 1114423i64;
                    l44 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l45 = s_i32_1;
                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l45, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l46 = s_i32_0;
            l47 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l50, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l50, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l50, 32u32, 8318823020889251897i64)?;
            ops::i64_store(vm, 0, l50, 40u32, 7791338837391581285i64)?;
            ops::i32_store8(vm, 0, l50, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l50, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l50, 50u32, 107i32)?;
            ops::i32_store8(vm, 0, l50, 51u32, 117i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
            l51 = s_i32_1;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l51, 16u32, 7957702707512483952i64)?;
            ops::i32_store8(vm, 0, l51, 24u32, 115i32)?;
            ops::i32_store8(vm, 0, l51, 25u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l51, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l46)?;
            ops::i32_store8(vm, 0, l53, 4u32, l47)?;
            ops::i32_store(vm, 0, l53, 8u32, l49)?;
            ops::i32_store(vm, 0, l53, 12u32, l52)?;
            l54 = l53;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l54);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_sub(l33, 2i64), host)?;
    l55 = s_i32_0;
    vm.deduct_1(host)?;
    l56 = 1i64;
    l57 = ops::i64_sub(l33, 1i64);
    l58 = 1i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l56, l57)) != 0 {
                break 'blk_6;
            }
            l59 = 1114112i64;
            l60 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l61 = s_i32_2;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l32, l56, l61, host)?;
            l62 = s_i32_0;
            'blk_8: {
                if l58 != 0 {
                    l63 = 1114424i64;
                    l64 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l65 = s_i32_1;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l62, l65, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                            l66 = s_i32_0;
                            l67 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            l69 = l68;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                            ops::i32_store(vm, 0, l70, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l70, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l70, 16u32, 8386658464824651349i64)?;
                            ops::i64_store(vm, 0, l70, 24u32, 3545212942387536997i64)?;
                            ops::i32_store8(vm, 0, l70, 32u32, 50i32)?;
                            ops::i32_store8(vm, 0, l70, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l70, 34u32, 105i32)?;
                            ops::i32_store8(vm, 0, l70, 35u32, 110i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l71 = s_i32_1;
                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                            ops::i32_store(vm, 0, l71, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l71, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l71, 16u32, 7310312400256070176i64)?;
                            ops::i32_store8(vm, 0, l71, 24u32, 32i32)?;
                            ops::i32_store8(vm, 0, l71, 25u32, 110i32)?;
                            ops::i32_store8(vm, 0, l71, 26u32, 111i32)?;
                            ops::i32_store8(vm, 0, l71, 27u32, 100i32)?;
                            ops::i32_store8(vm, 0, l71, 28u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l70, l71, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l72 = s_i32_1;
                            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                            ops::i32_store(vm, 0, l72, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l72, 8u32, 12i32)?;
                            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l72, 16u32, 2337497310896811040i64)?;
                            ops::i32_store8(vm, 0, l72, 24u32, 108i32)?;
                            ops::i32_store8(vm, 0, l72, 25u32, 105i32)?;
                            ops::i32_store8(vm, 0, l72, 26u32, 115i32)?;
                            ops::i32_store8(vm, 0, l72, 27u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l72, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l73 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, l66)?;
                            ops::i32_store8(vm, 0, l74, 4u32, l67)?;
                            ops::i32_store(vm, 0, l74, 8u32, l69)?;
                            ops::i32_store(vm, 0, l74, 12u32, l73)?;
                            l75 = l74;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l75);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l62, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l55, s_i32_1, host)?;
                    l58 = 0i32;
                } else {
                    l76 = 1114424i64;
                    l77 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l78 = s_i32_1;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l62, l78, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                            l79 = s_i32_0;
                            l80 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            l82 = l81;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l83, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l83, 24u32, 2319970853705696288i64)?;
                            ops::i32_store8(vm, 0, l83, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l83, 33u32, 101i32)?;
                            ops::i32_store8(vm, 0, l83, 34u32, 112i32)?;
                            ops::i32_store8(vm, 0, l83, 35u32, 97i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l84 = s_i32_1;
                            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                            ops::i32_store(vm, 0, l84, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l84, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l84, 16u32, 7955925892594950514i64)?;
                            ops::i32_store8(vm, 0, l84, 24u32, 32i32)?;
                            ops::i32_store8(vm, 0, l84, 25u32, 114i32)?;
                            ops::i32_store8(vm, 0, l84, 26u32, 101i32)?;
                            ops::i32_store8(vm, 0, l84, 27u32, 118i32)?;
                            ops::i32_store8(vm, 0, l84, 28u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l83, l84, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l85 = s_i32_1;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l85, 16u32, 7306087014282392434i64)?;
                            ops::i64_store(vm, 0, l85, 24u32, 2337497310896811040i64)?;
                            ops::i32_store8(vm, 0, l85, 32u32, 108i32)?;
                            ops::i32_store8(vm, 0, l85, 33u32, 105i32)?;
                            ops::i32_store8(vm, 0, l85, 34u32, 115i32)?;
                            ops::i32_store8(vm, 0, l85, 35u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l85, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, l79)?;
                            ops::i32_store8(vm, 0, l87, 4u32, l80)?;
                            ops::i32_store(vm, 0, l87, 8u32, l82)?;
                            ops::i32_store(vm, 0, l87, 12u32, l86)?;
                            l88 = l87;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l88);
                        } else {
                        }
                    }
                    l58 = 1i32;
                }
            }
            l56 = ops::i64_add(l56, 1i64);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l89 = s_i32_0;
    l90 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l55, host)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l89)?;
    ops::i32_store8(vm, 0, l94, 4u32, l90)?;
    ops::i32_store(vm, 0, l94, 8u32, l91)?;
    ops::i32_store(vm, 0, l94, 12u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_b286afceb10e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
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
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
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
    let mut l126: i64 = 0i64;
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
    let mut l146: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l8 = s_i32_0;
    l9 = 1116051i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l11, host)?;
    s_i32_0 = l8;
    'blk_1: {
        if l1 != 0 {
            s_i32_1 = l2;
        } else {
            l12 = 1114712i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_1 = l14;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l3 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l15, l4, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
        } else {
            l16 = 1114712i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l18, host)?;
        }
    }
    'blk_3: {
        if l5 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l19, l6, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
        } else {
            l20 = 1114712i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l22, host)?;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l24)?;
            ops::i32_store8(vm, 0, l29, 4u32, l25)?;
            ops::i32_store(vm, 0, l29, 8u32, l27)?;
            ops::i32_store(vm, 0, l29, 12u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l32 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        if ops::i64_lt_u(l32, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, 0i64, l35, host)?;
            l36 = 1114422i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l38, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l39 = 1114112i64;
                    l40 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_2;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, ops::i64_sub(l32, 1i64), l41, host)?;
                    l42 = 1114423i64;
                    l43 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_1;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l44, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l45 = s_i32_0;
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
            l49 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l49, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l49, 32u32, 7308339893509562425i64)?;
            ops::i64_store(vm, 0, l49, 40u32, 8223706451813953824i64)?;
            ops::i32_store8(vm, 0, l49, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l49, 49u32, 115i32)?;
            ops::i32_store8(vm, 0, l49, 50u32, 112i32)?;
            ops::i32_store8(vm, 0, l49, 51u32, 111i32)?;
            ops::i32_store8(vm, 0, l49, 52u32, 110i32)?;
            ops::i32_store8(vm, 0, l49, 53u32, 115i32)?;
            ops::i32_store8(vm, 0, l49, 54u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l49, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l45)?;
            ops::i32_store8(vm, 0, l51, 4u32, l46)?;
            ops::i32_store(vm, 0, l51, 8u32, l48)?;
            ops::i32_store(vm, 0, l51, 12u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l53 = s_i32_0;
    l54 = 1i64;
    l55 = ops::i64_sub(l32, 1i64);
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l54, l55)) != 0 {
                break 'blk_8;
            }
            l56 = 1114112i64;
            l57 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_2;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, l54, l58, host)?;
            l59 = 1114729i64;
            l60 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_1;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l61, host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l62 = s_i32_0;
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 2321378241474151456i64)?;
                    ops::i64_store(vm, 0, l66, 32u32, 7575166089654006388i64)?;
                    ops::i32_store8(vm, 0, l66, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l66, 41u32, 101i32)?;
                    ops::i32_store8(vm, 0, l66, 42u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l66, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l63)?;
                    ops::i32_store(vm, 0, l68, 8u32, l65)?;
                    ops::i32_store(vm, 0, l68, 12u32, l67)?;
                    l69 = l68;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l69);
                } else {
                }
            }
            l54 = ops::i64_add(l54, 1i64);
            'blk_11: {
                if ops::i64_ge_u(ops::i64_add(l54, 2i64), l55) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l70 = s_i32_0;
                    l71 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    l73 = l72;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7310575174812004948i64)?;
                    ops::i64_store(vm, 0, l74, 24u32, 3977019458677121124i64)?;
                    ops::i64_store(vm, 0, l74, 32u32, 2334391211922715680i64)?;
                    ops::i32_store8(vm, 0, l74, 40u32, 105i32)?;
                    ops::i32_store8(vm, 0, l74, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l74, 43u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l74, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, l70)?;
                    ops::i32_store8(vm, 0, l76, 4u32, l71)?;
                    ops::i32_store(vm, 0, l76, 8u32, l73)?;
                    ops::i32_store(vm, 0, l76, 12u32, l75)?;
                    l77 = l76;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l77);
                } else {
                }
            }
            l78 = 1114112i64;
            l79 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_2;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, l54, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l81 = s_i32_0;
            l82 = 1114112i64;
            l83 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l84 = s_i32_2;
            ops::i64_store(vm, 0, l84, 0u32, l82)?;
            ops::i64_store(vm, 0, l84, 8u32, l83)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, ops::i64_add(l54, 1i64), l84, host)?;
            vm.deduct_1(host)?;
            l85 = s_i32_0;
            l54 = ops::i64_add(l54, 2i64);
            'blk_12: {
                if ops::i64_ge_u(l54, l55) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l86 = s_i32_0;
                    l87 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l90, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l90, 24u32, 8295742030033285748i64)?;
                    ops::i64_store(vm, 0, l90, 32u32, 7575182543489229429i64)?;
                    ops::i64_store(vm, 0, l90, 40u32, 3691035384780955758i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                    l91 = s_i32_1;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l91, 16u32, 7957702707512483897i64)?;
                    ops::i32_store8(vm, 0, l91, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l91, 25u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l90, l91, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l86)?;
                    ops::i32_store8(vm, 0, l93, 4u32, l87)?;
                    ops::i32_store(vm, 0, l93, 8u32, l89)?;
                    ops::i32_store(vm, 0, l93, 12u32, l92)?;
                    l94 = l93;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l94);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l31, l54, host)?;
            l95 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l95, 8u32)?;
            l54 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l54, l55) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l96 = s_i32_0;
                    l97 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    l99 = l98;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l100, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l100, 24u32, 8007511653881574004i64)?;
                    ops::i64_store(vm, 0, l100, 32u32, 7955925900982577762i64)?;
                    ops::i64_store(vm, 0, l100, 40u32, 4121700967133692960i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l101 = s_i32_1;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l101, 16u32, 8317708090562933280i64)?;
                    ops::i32_store8(vm, 0, l101, 24u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l100, l101, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l102 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l96)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l97)?;
                    ops::i32_store(vm, 0, l103, 8u32, l99)?;
                    ops::i32_store(vm, 0, l103, 12u32, l102)?;
                    l104 = l103;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l31, l54, host)?;
            l105 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l105, 8u32)?;
            l54 = s_i64_0;
            'blk_14: {
                if ops::i64_ge_u(l54, l55) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l106 = 1114112i64;
                    l107 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l108 = s_i32_2;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, l54, l108, host)?;
                    vm.deduct_1(host)?;
                    l109 = 1114730i64;
                    l110 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l111 = s_i32_1;
                    ops::i64_store(vm, 0, l111, 0u32, l109)?;
                    ops::i64_store(vm, 0, l111, 8u32, l110)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l111, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l112 = s_i32_0;
                    l113 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                    l115 = l114;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                    ops::i32_store(vm, 0, l116, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l116, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l116, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l116, 24u32, 7142770793022251844i64)?;
                    ops::i64_store(vm, 0, l116, 32u32, 8367801831567617900i64)?;
                    ops::i64_store(vm, 0, l116, 40u32, 8388271400937351538i64)?;
                    ops::i32_store8(vm, 0, l116, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l116, 49u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l116, host)?;
                    l117 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, l112)?;
                    ops::i32_store8(vm, 0, l118, 4u32, l113)?;
                    ops::i32_store(vm, 0, l118, 8u32, l115)?;
                    ops::i32_store(vm, 0, l118, 12u32, l117)?;
                    l119 = l118;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l119);
                } else {
                }
            }
            l54 = ops::i64_add(l54, 1i64);
            l120 = l81;
            l121 = l85;
            s_i32_1 = ops::i32_load(vm, 0, l95, 0u32)?;
            l122 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l105, 0u32)?;
            l123 = s_i32_1;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_1;
            ops::i32_store(vm, 0, l124, 0u32, l120)?;
            ops::i32_store(vm, 0, l124, 4u32, l121)?;
            ops::i32_store(vm, 0, l124, 8u32, l122)?;
            ops::i32_store(vm, 0, l124, 12u32, l123)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l53, l124, host)?;
            'blk_16: {
                if ops::i64_lt_u(l54, l55) != 0 {
                    l125 = 1114112i64;
                    l126 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l127 = s_i32_2;
                    ops::i64_store(vm, 0, l127, 0u32, l125)?;
                    ops::i64_store(vm, 0, l127, 8u32, l126)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l31, l54, l127, host)?;
                    l128 = 1114424i64;
                    l129 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l130 = s_i32_1;
                    ops::i64_store(vm, 0, l130, 0u32, l128)?;
                    ops::i64_store(vm, 0, l130, 8u32, l129)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l130, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l131 = s_i32_0;
                            l132 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l133 = s_i32_0;
                            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                            l134 = l133;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                            l135 = s_i32_0;
                            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                            ops::i32_store(vm, 0, l135, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l135, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l135, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l135, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l135, 32u32, 2336916743122085218i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l136 = s_i32_1;
                            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                            ops::i32_store(vm, 0, l136, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l136, 8u32, 12i32)?;
                            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l136, 16u32, 7575166089654006388i64)?;
                            ops::i32_store8(vm, 0, l136, 24u32, 116i32)?;
                            ops::i32_store8(vm, 0, l136, 25u32, 101i32)?;
                            ops::i32_store8(vm, 0, l136, 26u32, 109i32)?;
                            ops::i32_store8(vm, 0, l136, 27u32, 115i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l135, l136, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l137 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store(vm, 0, l138, 0u32, l131)?;
                            ops::i32_store8(vm, 0, l138, 4u32, l132)?;
                            ops::i32_store(vm, 0, l138, 8u32, l134)?;
                            ops::i32_store(vm, 0, l138, 12u32, l137)?;
                            l139 = l138;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l139);
                        } else {
                        }
                    }
                    l54 = ops::i64_add(l54, 1i64);
                } else {
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l140 = s_i32_0;
    l141 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l53, host)?;
    l142 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l143 = s_i32_0;
    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
    l144 = l143;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l140)?;
    ops::i32_store8(vm, 0, l145, 4u32, l141)?;
    ops::i32_store(vm, 0, l145, 8u32, l142)?;
    ops::i32_store(vm, 0, l145, 12u32, l144)?;
    l146 = l145;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_42a0c42a576c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 1114758i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_6;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, 1i32, l5, 1i32, s_i32_4, 0i32, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l10 = s_i32_0;
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l10)?;
            ops::i32_store8(vm, 0, l14, 4u32, l11)?;
            ops::i32_store8(vm, 0, l14, 5u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l16 = s_i32_0;
    l17 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l18 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, l16)?;
    ops::i32_store8(vm, 0, l21, 4u32, l17)?;
    ops::i32_store8(vm, 0, l21, 5u32, l18)?;
    ops::i32_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_d89ab09bfa9c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114696i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l6, 1i32, l1, 1i32, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                l22 = s_i32_0;
                l23 = 1114722i64;
                l24 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l25 = s_i32_2;
                ops::i64_store(vm, 0, l25, 0u32, l23)?;
                ops::i64_store(vm, 0, l25, 8u32, l24)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
                l26 = 1114112i64;
                l27 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l28 = s_i32_6;
                ops::i64_store(vm, 0, l28, 0u32, l26)?;
                ops::i64_store(vm, 0, l28, 8u32, l27)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l8, 1i32, l25, 1i32, s_i32_4, 0i32, l28, host)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l30 = l8;
                        l31 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l32 = s_i32_0;
                        ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                        ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                        l33 = l32;
                        s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                        l34 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l35 = s_i32_0;
                        ops::i32_store(vm, 0, l35, 0u32, l30)?;
                        ops::i32_store8(vm, 0, l35, 4u32, l31)?;
                        ops::i32_store(vm, 0, l35, 8u32, l33)?;
                        ops::i32_store(vm, 0, l35, 12u32, l34)?;
                        l36 = l35;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l36);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                l39 = s_i32_0;
                l40 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l40, l39) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l38, ops::i32_mul(l40, 4i32)), 0u32)?;
                        l41 = s_i32_0;
                        'blk_8: {
                            l42 = l22;
                            s_i32_1 = ops::i32_load(vm, 0, l41, 12u32)?;
                            l43 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l44 = s_i32_1;
                            ops::i32_store(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l44, host)?;
                        }
                        l40 = ops::i32_add(l40, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l45 = l8;
    l46 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l16, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l45)?;
    ops::i32_store8(vm, 0, l50, 4u32, l46)?;
    ops::i32_store(vm, 0, l50, 8u32, l47)?;
    ops::i32_store(vm, 0, l50, 12u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_a7fa21c6b651_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = l6;
                    l8 = 0i32;
                    l9 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, l7)?;
                    ops::i32_store8(vm, 0, l11, 4u32, l8)?;
                    ops::i32_store8(vm, 0, l11, 5u32, l9)?;
                    ops::i32_store(vm, 0, l11, 8u32, l10)?;
                    l12 = l11;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_4: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l15, host)?;
                            l16 = 1114698i64;
                            l17 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l18 = s_i32_1;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l18, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                                    l19 = 1114112i64;
                                    l20 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l21 = s_i32_2;
                                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i64, l21, host)?;
                                    l22 = 1114727i64;
                                    l23 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l24 = s_i32_1;
                                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l24, host)?;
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
            'blk_6: {
                if s_i32_0 != 0 {
                    'blk_7: {
                        if l3 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                            l25 = 1114112i64;
                            l26 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l27 = s_i32_2;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i64, l27, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l2, host)?;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l28 = s_i32_0;
                    'blk_8: {
                        if l28 != 0 {
                            l29 = l6;
                            l30 = 1i32;
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            l33 = l32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store(vm, 0, l34, 0u32, l29)?;
                            ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                            ops::i32_store8(vm, 0, l34, 5u32, l31)?;
                            ops::i32_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_9: {
                if l3 != 0 {
                    l36 = l6;
                    l37 = 1114698i64;
                    l38 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
                    l41 = s_i32_0;
                    l42 = l2;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    let __t0 = l36;
                    let __t1 = l40;
                    let __t2 = l41;
                    let __t3 = l42;
                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            l43 = 1114698i64;
            l44 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l45 = s_i32_2;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            l46 = 1114112i64;
            l47 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l48 = s_i32_6;
            ops::i64_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l6, 1i32, l45, 1i32, s_i32_4, 0i32, l48, host)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l50 = l6;
                    l51 = 0i32;
                    l52 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l51)?;
                    ops::i32_store8(vm, 0, l54, 5u32, l52)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
                } else {
                }
            }
            l56 = l6;
            l57 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l58 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, l56)?;
            ops::i32_store8(vm, 0, l61, 4u32, l57)?;
            ops::i32_store8(vm, 0, l61, 5u32, l58)?;
            ops::i32_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
        } else {
        }
    }
    'blk_11: {
        if l3 != 0 {
            l63 = l0;
            l64 = 1114698i64;
            l65 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i64_store(vm, 0, l66, 0u32, l64)?;
            ops::i64_store(vm, 0, l66, 8u32, l65)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            l68 = s_i32_0;
            l69 = l2;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t4 = l63;
            let __t5 = l67;
            let __t6 = l68;
            let __t7 = l69;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    l70 = 1114698i64;
    l71 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l72 = s_i32_2;
    ops::i64_store(vm, 0, l72, 0u32, l70)?;
    ops::i64_store(vm, 0, l72, 8u32, l71)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l73 = 1114112i64;
    l74 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l75 = s_i32_6;
    ops::i64_store(vm, 0, l75, 0u32, l73)?;
    ops::i64_store(vm, 0, l75, 8u32, l74)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, 1i32, l72, 1i32, s_i32_4, 0i32, l75, host)?;
    l76 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
            l77 = s_i32_0;
            l78 = 0i32;
            l79 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l76, 12u32)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, l77)?;
            ops::i32_store8(vm, 0, l81, 4u32, l78)?;
            ops::i32_store8(vm, 0, l81, 5u32, l79)?;
            ops::i32_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
    l83 = s_i32_0;
    l84 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l76, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l85 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    l87 = l86;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, l83)?;
    ops::i32_store8(vm, 0, l88, 4u32, l84)?;
    ops::i32_store8(vm, 0, l88, 5u32, l85)?;
    ops::i32_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l89));
    }

    #[inline(never)]
    pub fn f_a7fa21c6b651(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a7fa21c6b651_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_38bc26024f7e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = 1114723i64;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    l9 = 1114683i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    l13 = 1114726i64;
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
    l19 = l18;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l21 = s_i32_0;
    l22 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l22, l21) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
            l23 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l4, l1, l23, host)?;
                l24 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l25 = l4;
                        l26 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store(vm, 0, l28, 0u32, l25)?;
                        ops::i32_store8(vm, 0, l28, 4u32, l26)?;
                        ops::i32_store(vm, 0, l28, 8u32, l27)?;
                        l29 = l28;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l29);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                l32 = s_i32_0;
                l33 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l33, l32) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                        l34 = s_i32_0;
                        'blk_7: {
                            s_i32_1 = ops::i32_load(vm, 0, l34, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l36 = l4;
                                    l37 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                    l38 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, l36)?;
                                    ops::i32_store8(vm, 0, l39, 4u32, l37)?;
                                    ops::i32_store(vm, 0, l39, 8u32, l38)?;
                                    l40 = l39;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l40);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 5u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l41 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l41, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l41, host)?;
                                            l42 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                                            l4 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l43 = l42;
                                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                    return Ok(l43);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    'blk_13: {
                                                        if ops::i32_eqz(l2) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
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
                                                    s_i32_1 = ops::i32_load(vm, 0, l42, 8u32)?;
                                                    l44 = l41;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l45 = s_i32_2;
                                                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                                    ops::i32_store(vm, 0, l45, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l45, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l45, 16u32, l44)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, l45, host)?;
                                                    l46 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                                                    l4 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l47 = l46;
                                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                            return Ok(l47);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l48 = l4;
                                                            l49 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
                                                            l50 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l51 = s_i32_0;
                                                            ops::i32_store(vm, 0, l51, 0u32, l48)?;
                                                            ops::i32_store8(vm, 0, l51, 4u32, l49)?;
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
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l33 = ops::i32_add(l33, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l22 = ops::i32_add(l22, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l53, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l55 = l54;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    'blk_21: {
                        if l2 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l54, 8u32)?;
                            l56 = l53;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l57 = s_i32_2;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l57, 16u32, l56)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, l57, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l59 = l58;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l59);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                                    'blk_25: {
                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            l61 = 1114112i64;
                                            l62 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l63 = s_i32_2;
                                            ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                            ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l60, 0i64, l63, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l64 = l4;
                                            l65 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                                            l66 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                            l67 = s_i32_0;
                                            ops::i32_store(vm, 0, l67, 0u32, l64)?;
                                            ops::i32_store8(vm, 0, l67, 4u32, l65)?;
                                            ops::i32_store(vm, 0, l67, 8u32, l66)?;
                                            l68 = l67;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l68);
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
    l69 = l4;
    l70 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l73 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l73, 0u32, l69)?;
    ops::i32_store8(vm, 0, l73, 4u32, l70)?;
    ops::i32_store(vm, 0, l73, 8u32, l72)?;
    l74 = l73;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_ac8e1eb939c8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l0;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store8(vm, 0, l12, 4u32, l6)?;
            ops::i32_store8(vm, 0, l12, 5u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l4, host)?;
    l14 = s_i32_0;
    l15 = l0;
    l16 = 1114723i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    l20 = 1114683i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    l24 = 1114726i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 16u32, l19)?;
    ops::i32_store(vm, 0, l28, 20u32, l23)?;
    ops::i32_store(vm, 0, l28, 24u32, l27)?;
    l29 = l28;
    l30 = l29;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l32 = s_i32_0;
    l33 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l33, l32) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
            l34 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l15, l1, l34, host)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                l15 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l36 = l15;
                        l37 = 2i32;
                        l38 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l35, 12u32)?;
                        l39 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l40 = s_i32_0;
                        ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                        ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                        l41 = l40;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l42 = s_i32_0;
                        ops::i32_store(vm, 0, l42, 0u32, l36)?;
                        ops::i32_store8(vm, 0, l42, 4u32, l37)?;
                        ops::i32_store8(vm, 0, l42, 5u32, l38)?;
                        ops::i32_store(vm, 0, l42, 8u32, l39)?;
                        ops::i32_store(vm, 0, l42, 12u32, l41)?;
                        l43 = l42;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l43);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                l46 = s_i32_0;
                l47 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l47, l46) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                        l48 = s_i32_0;
                        'blk_8: {
                            s_i32_1 = ops::i32_load(vm, 0, l48, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, s_i32_1, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l50 = l15;
                                    l51 = 2i32;
                                    l52 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                    l55 = l54;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l50)?;
                                    ops::i32_store8(vm, 0, l56, 4u32, l51)?;
                                    ops::i32_store8(vm, 0, l56, 5u32, l52)?;
                                    ops::i32_store(vm, 0, l56, 8u32, l53)?;
                                    ops::i32_store(vm, 0, l56, 12u32, l55)?;
                                    l57 = l56;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 5u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l58, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l15, l58, l14, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_ac8e1eb939c8(vm, dispatch, g_map, c_map, l15, s_i32_1, l14, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                }
                            }
                            l59 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l60 = l59;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l60);
                                } else {
                                }
                            }
                        }
                        l47 = ops::i32_add(l47, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l33 = ops::i32_add(l33, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l61 = l15;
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
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l69);
    }

    #[inline(never)]
    pub fn f_020eb786c566(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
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
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_lt_u(l4, 2i64) != 0 {
            l5 = l0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_2;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l4, 1i64), l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l12 = l0;
            l13 = 1i64;
            l14 = ops::i64_sub(l4, 1i64);
            'blk_5: {
                if ops::i64_le_u(l13, l14) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l14, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l12, l13, l14, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = l23;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_9222c59c9d86(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    l7 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    l10 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l9)) != 0 {
                break 'blk_1;
            }
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_2;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l10, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l15 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l15, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l15, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l14, host)?;
                    l16 = ops::i64_add(l10, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l16, l9) != 0 {
                            l17 = 1114112i64;
                            l18 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l19 = s_i32_3;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l16, l19, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                            l10 = ops::i64_add(l16, 1i64);
                        } else {
                            l10 = l16;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l15, 203i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l15, 6i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    'blk_8: {
                        if ops::i32_eq(l15, 203i32) != 0 {
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
                        }
                    }
                    l20 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l14, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l10, l9)) != 0 {
                                break 'blk_9;
                            }
                            l21 = 1114112i64;
                            l22 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_2;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l10, l23, host)?;
                            l24 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l24, host)?;
                            l10 = ops::i64_add(l10, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l24, host)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, l20) != 0 {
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
                if ops::i32_eq(l15, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l14, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l10, l9)) != 0 {
                                break 'blk_13;
                            }
                            l25 = 1114112i64;
                            l26 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l27 = s_i32_2;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l10, l27, host)?;
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l28, host)?;
                            l29 = s_i32_0;
                            'blk_15: {
                                if ops::i32_eq(l29, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l29, 2239i32);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l28, host)?;
                                    l30 = ops::i64_add(l10, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l30, l9) != 0 {
                                            l31 = 1114112i64;
                                            l32 = 0i64;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l33 = s_i32_3;
                                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l30, l33, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                                            l10 = ops::i64_add(l30, 1i64);
                                        } else {
                                            l10 = l30;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l28, host)?;
                            l10 = ops::i64_add(l10, 1i64);
                            'blk_18: {
                                if ops::i32_eq(l29, 271i32) != 0 {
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
                if ops::i32_ne(l15, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l14, s_i32_2, l7, l3, l4, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l35 = l6;
                                    l36 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l35)?;
                                    ops::i32_store8(vm, 0, l38, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l34, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, s_i32_1, host)?;
                                    l10 = ops::i64_add(l10, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_23: {
                        if ops::i32_eq(l15, 1927i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l15, 260i32);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l7 = ops::i64_add(l7, 1i64);
                        } else {
                            'blk_25: {
                                if ops::i32_eq(l15, 1928i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l15, 261i32);
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i64_gt_u(l7, 0i64);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l7 = ops::i64_sub(l7, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l14, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l14, host)?;
            l40 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_28: {
                if ops::i32_ne(l40, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l14, s_i32_2, l7, l3, l4, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l42 = l6;
                                    l43 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store(vm, 0, l45, 0u32, l42)?;
                                    ops::i32_store8(vm, 0, l45, 4u32, l43)?;
                                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                                    l46 = l45;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l46);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, s_i32_1, host)?;
                                    l10 = ops::i64_add(l10, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l14, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l47, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 14usize, l6, l14, l47, l7, l3, l4, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                    'blk_33: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l49 = l48;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(l49);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l48, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, s_i32_1, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l47, s_i32_1, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l47, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l14, l47, l7, l3, l4, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            l51 = l6;
                            l52 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, l51)?;
                            ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                            ops::i32_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(l55);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l50, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, s_i32_1, host)?;
                            l10 = ops::i64_add(l10, 1i64);
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l14, host)?;
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l56 = l6;
    l57 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l8, host)?;
    l58 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, l56)?;
    ops::i32_store8(vm, 0, l59, 4u32, l57)?;
    ops::i32_store(vm, 0, l59, 8u32, l58)?;
    l60 = l59;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l60);
    }

    #[inline(never)]
    pub fn f_facaaf664eb7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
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
    let mut l29: i32 = 0i32;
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
    l3 = 0i64;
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
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l9 = ops::i64_add(l3, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l9, l2) != 0 {
                            s_i64_0 = ops::i64_add(l9, 1i64);
                        } else {
                            s_i64_0 = l9;
                        }
                    }
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_7;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l13 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_9: {
                                if ops::i32_eq(l13, 204i32) != 0 {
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
                if ops::i32_eq(l8, 6i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_11;
                            }
                            l14 = 1114112i64;
                            l15 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l16 = s_i32_2;
                            ops::i64_store(vm, 0, l16, 0u32, l14)?;
                            ops::i64_store(vm, 0, l16, 8u32, l15)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l16, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l17 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l17, 7i32) != 0 {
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
                if ops::i32_eq(l8, 270i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_15;
                            }
                            l18 = 1114112i64;
                            l19 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l20 = s_i32_2;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l20, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l21 = s_i32_0;
                            'blk_17: {
                                if ops::i32_eq(l21, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l21, 2239i32);
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l22 = ops::i64_add(l3, 1i64);
                                    'blk_19: {
                                        if ops::i64_lt_u(l22, l2) != 0 {
                                            s_i64_0 = ops::i64_add(l22, 1i64);
                                        } else {
                                            s_i64_0 = l22;
                                        }
                                    }
                                    l3 = s_i64_0;
                                    continue 'blk_16;
                                } else {
                                }
                            }
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_20: {
                                if ops::i32_eq(l21, 271i32) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_21: {
                if ops::i32_ne(l8, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l23 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l23);
                        } else {
                        }
                    }
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
            l24 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_23: {
                if ops::i32_ne(l24, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l25 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l25);
                        } else {
                        }
                    }
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l26, host)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l27);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l26, s_i32_1, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l26, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    l28 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l28);
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l29 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_fafc3192eb56(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 6i64, host)?;
    l3 = s_i32_0;
    l4 = 1116051i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l6, host)?;
    l7 = 1114729i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l10 = s_i32_0;
    l11 = 1114315i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l13, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l14 = 1114367i64;
            l15 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_1;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l16, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l17 = 1114728i64;
                    l18 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_1;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l19, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = 1114367i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l22, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l10, host)?;
    l23 = 1114712i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l25, host)?;
    l26 = 1114730i64;
    l27 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_1;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l28, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l29 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l30 = s_i32_1;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l30, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l30, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l30, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l30, 19u32, 188i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l30, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l31 = l0;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l31)?;
            ops::i32_store8(vm, 0, l37, 4u32, l32)?;
            ops::i32_store(vm, 0, l37, 8u32, l34)?;
            ops::i32_store(vm, 0, l37, 12u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l39 = s_i32_1;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l39, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l39, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l39, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l39, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l39, 19u32, 134i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l39, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l40 = l0;
            l41 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 7954874407375302472i64)?;
            ops::i64_store(vm, 0, l44, 24u32, 3539938451365586281i64)?;
            ops::i64_store(vm, 0, l44, 32u32, 7306087014279492409i64)?;
            ops::i32_store8(vm, 0, l44, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l44, 41u32, 113i32)?;
            ops::i32_store8(vm, 0, l44, 42u32, 117i32)?;
            ops::i32_store8(vm, 0, l44, 43u32, 101i32)?;
            ops::i32_store8(vm, 0, l44, 44u32, 114i32)?;
            ops::i32_store8(vm, 0, l44, 45u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l44, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l40)?;
            ops::i32_store8(vm, 0, l46, 4u32, l41)?;
            ops::i32_store(vm, 0, l46, 8u32, l43)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    'blk_6: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            l48 = l29;
            l49 = 0i64;
            l50 = 4i64;
            'blk_7: {
                if ops::i64_le_u(l49, l50) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l50, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l51 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l48, l49, l50, host)?;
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
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                    l59 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l60 = s_i32_1;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l60, 16u32, 244i32)?;
                    ops::i32_store8(vm, 0, l60, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l60, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l60, 19u32, 168i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l59, l60, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l61 = s_i32_0;
            'blk_10: {
                if l61 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l29, host)?;
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l63 = l0;
                            l64 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            l66 = l65;
                            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                            l67 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, l63)?;
                            ops::i32_store8(vm, 0, l68, 4u32, l64)?;
                            ops::i32_store(vm, 0, l68, 8u32, l66)?;
                            ops::i32_store(vm, 0, l68, 12u32, l67)?;
                            l69 = l68;
                            vm.deduct_1(host)?;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l69);
                        } else {
                        }
                    }
                    l70 = l0;
                    l71 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    l73 = l72;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7308623593077498189i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l74, 24u32, 3691035384780955748i64)?;
                    ops::i64_store(vm, 0, l74, 32u32, 7286935679126085689i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 8315177770693915250i64)?;
                    ops::i32_store8(vm, 0, l75, 24u32, 112i32)?;
                    ops::i32_store8(vm, 0, l75, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l75, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l75, 27u32, 115i32)?;
                    ops::i32_store8(vm, 0, l75, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l74, l75, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l70)?;
                    ops::i32_store8(vm, 0, l77, 4u32, l71)?;
                    ops::i32_store(vm, 0, l77, 8u32, l73)?;
                    ops::i32_store(vm, 0, l77, 12u32, l76)?;
                    l78 = l77;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l78);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l29, host)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l80 = l0;
            l81 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l84, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l84, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l84, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l84, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l84, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l84, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l84, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l84, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l83)?;
            ops::i32_store(vm, 0, l86, 12u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l87);
        } else {
        }
    }
    l88 = l0;
    l89 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
    l90 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
    l92 = l91;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, l88)?;
    ops::i32_store8(vm, 0, l93, 4u32, l89)?;
    ops::i32_store(vm, 0, l93, 8u32, l90)?;
    ops::i32_store(vm, 0, l93, 12u32, l92)?;
    vm.deduct_1(host)?;
    l94 = l93;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_0ab9a5ddda7a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114376i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(4i64, ops::i64_add(ops::i64_extend_i32_u(s_i32_1), ops::i64_extend_i32_u(s_i32_2))), host)?;
    l8 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 158i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 148i32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l7, host)?;
    l10 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    let __t0 = l10;
    let __t1 = l11;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 7usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0ab9a5ddda7a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0ab9a5ddda7a_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2cb90100e717(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114722i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_6;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l3, 1i32, l6, 1i32, s_i32_4, 0i32, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l3;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l23 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l23, host)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l25 = l3;
                                l26 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l27 = s_i32_0;
                                ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                l28 = l27;
                                s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                                l29 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l30 = s_i32_0;
                                ops::i32_store(vm, 0, l30, 0u32, l25)?;
                                ops::i32_store8(vm, 0, l30, 4u32, l26)?;
                                ops::i32_store(vm, 0, l30, 8u32, l28)?;
                                ops::i32_store(vm, 0, l30, 12u32, l29)?;
                                l31 = l30;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l31);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l32 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l33 = l3;
                                        l34 = 1i32;
                                        l35 = l32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l36 = s_i32_0;
                                        ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                                        ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                                        l37 = l36;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l38 = s_i32_0;
                                        ops::i32_store(vm, 0, l38, 0u32, l33)?;
                                        ops::i32_store8(vm, 0, l38, 4u32, l34)?;
                                        ops::i32_store(vm, 0, l38, 8u32, l35)?;
                                        ops::i32_store(vm, 0, l38, 12u32, l37)?;
                                        l39 = l38;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l39);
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
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l40 = l3;
    l41 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    l43 = l42;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    l45 = l44;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i32_store(vm, 0, l46, 0u32, l40)?;
    ops::i32_store8(vm, 0, l46, 4u32, l41)?;
    ops::i32_store(vm, 0, l46, 8u32, l43)?;
    ops::i32_store(vm, 0, l46, 12u32, l45)?;
    l47 = l46;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l47);
    }

    #[inline(never)]
    pub fn f_81dfa39734f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114686i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l3;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l8)?;
            ops::i32_store8(vm, 0, l13, 4u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l20 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l20, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l20, host)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l22 = l3;
                                l23 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l24 = s_i32_0;
                                ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                                ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                                l25 = l24;
                                s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                                l26 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l27 = s_i32_0;
                                ops::i32_store(vm, 0, l27, 0u32, l22)?;
                                ops::i32_store8(vm, 0, l27, 4u32, l23)?;
                                ops::i32_store(vm, 0, l27, 8u32, l25)?;
                                ops::i32_store(vm, 0, l27, 12u32, l26)?;
                                l28 = l27;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l28);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                l29 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l30 = l3;
                                        l31 = 1i32;
                                        l32 = l29;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l33 = s_i32_0;
                                        ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                        ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                        l34 = l33;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l35 = s_i32_0;
                                        ops::i32_store(vm, 0, l35, 0u32, l30)?;
                                        ops::i32_store8(vm, 0, l35, 4u32, l31)?;
                                        ops::i32_store(vm, 0, l35, 8u32, l32)?;
                                        ops::i32_store(vm, 0, l35, 12u32, l34)?;
                                        l36 = l35;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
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
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l37 = l3;
    l38 = 1i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, l37)?;
    ops::i32_store8(vm, 0, l43, 4u32, l38)?;
    ops::i32_store(vm, 0, l43, 8u32, l40)?;
    ops::i32_store(vm, 0, l43, 12u32, l42)?;
    l44 = l43;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_bc1283976fc1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = 1114684i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store8(vm, 0, l13, 5u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l20 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l20, host)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                        l8 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l22 = l8;
                                l23 = 0i32;
                                l24 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                                l25 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l26 = s_i32_0;
                                ops::i32_store(vm, 0, l26, 0u32, l22)?;
                                ops::i32_store8(vm, 0, l26, 4u32, l23)?;
                                ops::i32_store8(vm, 0, l26, 5u32, l24)?;
                                ops::i32_store(vm, 0, l26, 8u32, l25)?;
                                l27 = l26;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l27);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l28 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                        l29 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l2, host)?;
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                l30 = l8;
                                                l31 = 1i32;
                                                l32 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l33 = s_i32_0;
                                                ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                                ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                                l34 = l33;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l35 = s_i32_0;
                                                ops::i32_store(vm, 0, l35, 0u32, l30)?;
                                                ops::i32_store8(vm, 0, l35, 4u32, l31)?;
                                                ops::i32_store8(vm, 0, l35, 5u32, l32)?;
                                                ops::i32_store(vm, 0, l35, 8u32, l34)?;
                                                l36 = l35;
                                                vm.set_mapped_i32(g_map, 0usize, l3)?;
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
                    } else {
                    }
                }
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l37 = l8;
    l38 = 1i32;
    l39 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l37)?;
    ops::i32_store8(vm, 0, l42, 4u32, l38)?;
    ops::i32_store8(vm, 0, l42, 5u32, l39)?;
    ops::i32_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_0518725c57b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114698i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_6;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l6, 1i32, l1, 0i32, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l11;
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store8(vm, 0, l16, 5u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l23 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l23, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l11, l23, l2, host)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                        'blk_6: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l25 = l24;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l25);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 5u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l26 = l11;
                                l27 = 1i32;
                                l28 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l29 = s_i32_0;
                                ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                l30 = l29;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                l31 = s_i32_0;
                                ops::i32_store(vm, 0, l31, 0u32, l26)?;
                                ops::i32_store8(vm, 0, l31, 4u32, l27)?;
                                ops::i32_store8(vm, 0, l31, 5u32, l28)?;
                                ops::i32_store(vm, 0, l31, 8u32, l30)?;
                                l32 = l31;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l32);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l33 = l11;
    l34 = 1i32;
    l35 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, l33)?;
    ops::i32_store8(vm, 0, l38, 4u32, l34)?;
    ops::i32_store8(vm, 0, l38, 5u32, l35)?;
    ops::i32_store(vm, 0, l38, 8u32, l37)?;
    l39 = l38;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_1ec92a617f96(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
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
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l10 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l10, host)?;
    l11 = s_i32_0;
    l12 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l12, l10)) != 0 {
                break 'blk_2;
            }
            l13 = 1114112i64;
            l14 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_2;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l12, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
            l17 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l17, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l17, 2239i32);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l16, host)?;
                    l18 = ops::i64_add(l12, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l18, l10) != 0 {
                            l19 = 1114112i64;
                            l20 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l21 = s_i32_3;
                            ops::i64_store(vm, 0, l21, 0u32, l19)?;
                            ops::i64_store(vm, 0, l21, 8u32, l20)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l18, l21, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, s_i32_1, host)?;
                            l12 = ops::i64_add(l18, 1i64);
                        } else {
                            l12 = l18;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_7: {
                if ops::i32_eq(l17, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l16, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l22, host)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l23 = 1114372i64;
                            l24 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l25 = s_i32_1;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            l26 = l25;
                            l27 = l16;
                            l28 = 1114373i64;
                            l29 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l30 = s_i32_1;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l32 = s_i32_1;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l32, 16u32, l26)?;
                            ops::i32_store(vm, 0, l32, 20u32, l27)?;
                            ops::i32_store(vm, 0, l32, 24u32, l31)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l9, l32, l2, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                            l9 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l34 = l33;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l34);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
                                    l35 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                            l36 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l36, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l11, s_i32_1, host)?;
                                            l12 = ops::i64_add(l12, 1i64);
                                            continue 'blk_3;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                            l37 = s_i32_0;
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
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l16, host)?;
            l12 = ops::i64_add(l12, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l38 = l9;
    l39 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
    l40 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, l38)?;
    ops::i32_store8(vm, 0, l41, 4u32, l39)?;
    ops::i32_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_8ed32075c573(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l4, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l4)) != 0 {
                break 'blk_1;
            }
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            l11 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l11, 2239i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l10, host)?;
                    l12 = ops::i64_add(l6, 1i64);
                    'blk_4: {
                        if ops::i64_lt_u(l12, l4) != 0 {
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l12, l15, host)?;
                            l16 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l6, 2i64), l4);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l17 = 1114367i64;
                                    l18 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l19 = s_i32_1;
                                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l19, host)?;
                                    l20 = 1114112i64;
                                    l21 = 0i64;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l22 = s_i32_3;
                                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l6, 2i64), l22, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
                                    l6 = ops::i64_add(l6, 3i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, l1) != 0 {
                                    l23 = 1114367i64;
                                    l24 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l25 = s_i32_1;
                                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l25, host)?;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l16, host)?;
                            l6 = ops::i64_add(l12, 1i64);
                        } else {
                            l6 = l12;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l11, 255i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l10, host)?;
                    l26 = ops::i64_add(l6, 1i64);
                    'blk_9: {
                        if ops::i64_lt_u(l26, l4) != 0 {
                            l27 = 1114112i64;
                            l28 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_3;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l26, l29, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
                            l6 = ops::i64_add(l26, 1i64);
                        } else {
                            l6 = l26;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l11, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if l2 != 0 {
                            'blk_12: {
                                if ops::i64_eq(l6, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    'blk_13: {
                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l11, 262i32);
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
            l30 = s_i32_0;
            'blk_14: {
                if l30 != 0 {
                    l31 = 1114367i64;
                    l32 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l33 = s_i32_1;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l33, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l10, host)?;
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l34 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_0cb8b035d4ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l6, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l17 = ops::i64_extend_i32_u(s_i32_0);
    l18 = 1114112i64;
    l19 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l16, 0i64, l20, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l21 = s_i32_0;
    'blk_3: {
        if ops::i32_ge_u(l21, 584i32) != 0 {
            s_i32_0 = ops::i32_le_u(l21, 593i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_5: {
                if ops::i32_eq(l21, 610i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l21, 627i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l21, 638i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l21, 645i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l21, 646i32);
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
    'blk_9: {
        if ops::i32_eq(l21, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l21, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if ops::i32_eq(l21, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l21, 2240i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_13: {
                                        if ops::i32_eq(l21, 2206i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_14: {
                                                if ops::i32_eq(l21, 2217i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_15: {
                                                        if ops::i32_eq(l21, 2223i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_16: {
                                                                if ops::i32_eq(l21, 2224i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_17: {
                                                                        if ops::i32_eq(l21, 2230i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_18: {
                                                                                if ops::i32_eq(l21, 2199i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_eq(l21, 2200i32);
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
    l23 = s_i32_0;
    'blk_19: {
        if ops::i64_gt_u(l17, 0i64) != 0 {
            'blk_20: {
                if ops::i32_eqz(l22) != 0 {
                    'blk_21: {
                        if ops::i32_eqz(l23) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l16, host)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l16, host)?;
                                    'blk_23: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l16, host)?;
                                            'blk_24: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l16, host)?;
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
    l24 = s_i32_0;
    'blk_25: {
        if ops::i32_eqz(l24) != 0 {
            l25 = l13;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l25)?;
            ops::i32_store8(vm, 0, l29, 4u32, l26)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l6, host)?;
    l31 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l13, l16, l31, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l33 = l32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l33);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l3, l4, host)?;
    l34 = s_i32_0;
    l35 = l13;
    l36 = 1i32;
    l37 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, l35)?;
    ops::i32_store8(vm, 0, l38, 4u32, l36)?;
    ops::i32_store(vm, 0, l38, 8u32, l37)?;
    l39 = l38;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_f12144a4acdb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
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
            'blk_3: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l9, l3) != 0 {
                            l10 = l5;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l10);
                        } else {
                            l5 = ops::i64_add(l5, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = l2;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_88f7c6a45398(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = 1i64;
    l6 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l6, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l5, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l6, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l10 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l10, 255i32) != 0 {
                    l6 = ops::i64_add(l6, 2i64);
                } else {
                    'blk_5: {
                        if ops::i32_eq(l10, 262i32) != 0 {
                            l5 = ops::i64_add(l5, 1i64);
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l10, 263i32) != 0 {
                                    l5 = ops::i64_sub(l5, 1i64);
                                    'blk_7: {
                                        if ops::i64_eq(l5, 0i64) != 0 {
                                            l11 = l6;
                                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                                            return Ok(l11);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    l6 = ops::i64_add(l6, 1i64);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = l3;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_deb32ee3b05d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, 271i32, host)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l4, l2) != 0 {
            l5 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l1, 1i64), l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = ops::i64_lt_u(ops::i64_add(l1, 2i64), l4);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l15 = s_i32_0;
            l16 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l13, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l19 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l20 = s_i32_0;
            l21 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l19)?;
            ops::i32_store(vm, 0, l22, 4u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l23);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 2i64), l4, l2, host)?;
    l24 = s_i64_0;
    'blk_5: {
        if ops::i64_ge_u(ops::i64_add(l24, 1i64), l4) != 0 {
            l25 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l26 = s_i32_0;
            l27 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l25)?;
            ops::i32_store(vm, 0, l28, 4u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l29);
        } else {
        }
    }
    l30 = 1i32;
    l31 = 263i32;
    l32 = ops::i64_add(l24, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
    ops::i32_store(vm, 0, l33, 4u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    l34 = l33;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_a61d2127205a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, 261i32, host)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l4, l2) != 0 {
            l5 = 0i32;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l8);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 3usize, l0, ops::i64_add(l1, 2i64), l4, l2, host)?;
    l9 = s_i64_0;
    'blk_2: {
        if ops::i64_ge_u(l9, l4) != 0 {
            l10 = 0i32;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    l14 = 1i32;
    l15 = ops::i64_add(l9, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store8(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_bc153244ad17_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l6, host)?;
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
    l7 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l7) != 0 {
            l8 = l0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l8)?;
            ops::i32_store8(vm, 0, l12, 4u32, l9)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
        }
    }
    l14 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l6, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l17, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l17, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l17, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l17, host)?;
                        }
                    }
                }
            }
        }
    }
    l18 = s_i32_0;
    'blk_9: {
        if ops::i32_eqz(l18) != 0 {
            l19 = l14;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l19)?;
            ops::i32_store8(vm, 0, l23, 4u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    l25 = l14;
    l26 = l17;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l2, l6, host)?;
    l27 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    let __t0 = l25;
    let __t1 = l26;
    let __t2 = l27;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 12usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_bc153244ad17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bc153244ad17_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d83017e8c167(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l6 = s_i32_0;
    l7 = 1114697i64;
    l8 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_2;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_6;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, 1i32, l9, 1i32, l1, 0i32, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l5;
            l15 = 0i32;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l14)?;
            ops::i32_store8(vm, 0, l18, 4u32, l15)?;
            ops::i32_store8(vm, 0, l18, 5u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l19)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    l26 = s_i32_0;
    l27 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l27, l26) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
            l28 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l29 = s_i32_0;
                'blk_5: {
                    if l2 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l29, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l30 = l5;
                        l31 = 1i32;
                        l32 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l33 = s_i32_0;
                        ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                        ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                        l34 = l33;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l35 = s_i32_0;
                        ops::i32_store(vm, 0, l35, 0u32, l30)?;
                        ops::i32_store8(vm, 0, l35, 4u32, l31)?;
                        ops::i32_store8(vm, 0, l35, 5u32, l32)?;
                        ops::i32_store(vm, 0, l35, 8u32, l34)?;
                        l36 = l35;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                        ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                        l38 = l37;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, l36)?;
                        ops::i32_store(vm, 0, l39, 4u32, l38)?;
                        l40 = l39;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l40);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, l29, host)?;
            }
            l27 = ops::i32_add(l27, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l41 = 1114697i64;
    l42 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_2;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    l44 = 1114112i64;
    l45 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_4;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, 1i32, l43, 0i32, l46, 1i32, l1, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l48 = l5;
            l49 = 0i32;
            l50 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l47, 12u32)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l48)?;
            ops::i32_store8(vm, 0, l52, 4u32, l49)?;
            ops::i32_store8(vm, 0, l52, 5u32, l50)?;
            ops::i32_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l53)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
    l60 = s_i32_0;
    l61 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l61, l60) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l59, ops::i32_mul(l61, 4i32)), 0u32)?;
            l62 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l63 = s_i32_0;
                'blk_11: {
                    if l2 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l63, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_12: {
                    if s_i32_0 != 0 {
                        l64 = l5;
                        l65 = 1i32;
                        l66 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l67 = s_i32_0;
                        ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                        ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                        l68 = l67;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l69 = s_i32_0;
                        ops::i32_store(vm, 0, l69, 0u32, l64)?;
                        ops::i32_store8(vm, 0, l69, 4u32, l65)?;
                        ops::i32_store8(vm, 0, l69, 5u32, l66)?;
                        ops::i32_store(vm, 0, l69, 8u32, l68)?;
                        l70 = l69;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l71 = s_i32_0;
                        ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                        ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                        l72 = l71;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l73 = s_i32_0;
                        ops::i32_store(vm, 0, l73, 0u32, l70)?;
                        ops::i32_store(vm, 0, l73, 4u32, l72)?;
                        l74 = l73;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l74);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, l63, host)?;
            }
            l61 = ops::i32_add(l61, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l75 = l5;
    l76 = 1i32;
    l77 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l75)?;
    ops::i32_store8(vm, 0, l80, 4u32, l76)?;
    ops::i32_store8(vm, 0, l80, 5u32, l77)?;
    ops::i32_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, l81)?;
    ops::i32_store(vm, 0, l83, 4u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_bbbc25bb27ef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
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
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l6 = s_i32_0;
    l7 = 1114723i64;
    l8 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_2;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, l1, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l5;
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store8(vm, 0, l15, 4u32, l12)?;
            ops::i32_store8(vm, 0, l15, 5u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_4: {
                s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l27 = l26;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                        ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                        l29 = l28;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l30 = s_i32_0;
                        ops::i32_store(vm, 0, l30, 0u32, l27)?;
                        ops::i32_store(vm, 0, l30, 4u32, l29)?;
                        l31 = l30;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l31);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 5u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                l32 = s_i32_0;
                l33 = 0i32;
                l35 = 0i64;
                l36 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l37 = s_i32_0;
                ops::i64_store(vm, 0, l37, 0u32, l35)?;
                ops::i64_store(vm, 0, l37, 8u32, l36)?;
                l34 = l37;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l32, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, l32, host)?;
                        l38 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l39 = l5;
                                l40 = 0i32;
                                l41 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                l42 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l43 = s_i32_0;
                                ops::i32_store(vm, 0, l43, 0u32, l39)?;
                                ops::i32_store8(vm, 0, l43, 4u32, l40)?;
                                ops::i32_store8(vm, 0, l43, 5u32, l41)?;
                                ops::i32_store(vm, 0, l43, 8u32, l42)?;
                                l44 = l43;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l45 = s_i32_0;
                                ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                l46 = l45;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store(vm, 0, l47, 0u32, l44)?;
                                ops::i32_store(vm, 0, l47, 4u32, l46)?;
                                l48 = l47;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l48);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l33 = 1i32;
                                s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                l49 = 1114112i64;
                                l50 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l51 = s_i32_2;
                                ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, l51, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                l34 = s_i32_0;
                            } else {
                            }
                        }
                    } else {
                        l33 = 1i32;
                        l34 = l32;
                    }
                }
                'blk_11: {
                    if l33 != 0 {
                        'blk_12: {
                            if l2 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l34, l3, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_13: {
                            if s_i32_0 != 0 {
                                l52 = l5;
                                l53 = 1i32;
                                l54 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l55 = s_i32_0;
                                ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                l56 = l55;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l57 = s_i32_0;
                                ops::i32_store(vm, 0, l57, 0u32, l52)?;
                                ops::i32_store8(vm, 0, l57, 4u32, l53)?;
                                ops::i32_store8(vm, 0, l57, 5u32, l54)?;
                                ops::i32_store(vm, 0, l57, 8u32, l56)?;
                                l58 = l57;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                l60 = l59;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l61 = s_i32_0;
                                ops::i32_store(vm, 0, l61, 0u32, l58)?;
                                ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                l62 = l61;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l62);
                            } else {
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l6, l34, host)?;
                    } else {
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l63 = l5;
    l64 = 1i32;
    l65 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l6, host)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, l69)?;
    ops::i32_store(vm, 0, l71, 4u32, l70)?;
    l72 = l71;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_a543ffb97c6b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l6;
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store8(vm, 0, l15, 4u32, l12)?;
            ops::i32_store8(vm, 0, l15, 5u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
        }
    }
    l21 = s_i32_0;
    l22 = l21;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_5: {
                l27 = 1114722i64;
                l28 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l29 = s_i32_2;
                ops::i64_store(vm, 0, l29, 0u32, l27)?;
                ops::i64_store(vm, 0, l29, 8u32, l28)?;
                l30 = 1114112i64;
                l31 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l32 = s_i32_4;
                ops::i64_store(vm, 0, l32, 0u32, l30)?;
                ops::i64_store(vm, 0, l32, 8u32, l31)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l26, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l29, 0i32, l32, 1i32, s_i32_6, host)?;
                l33 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l34 = l6;
                        l35 = 0i32;
                        l36 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l33, 12u32)?;
                        l37 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l38 = s_i32_0;
                        ops::i32_store(vm, 0, l38, 0u32, l34)?;
                        ops::i32_store8(vm, 0, l38, 4u32, l35)?;
                        ops::i32_store8(vm, 0, l38, 5u32, l36)?;
                        ops::i32_store(vm, 0, l38, 8u32, l37)?;
                        l39 = l38;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l40 = s_i32_0;
                        ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                        ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                        l41 = l40;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l42 = s_i32_0;
                        ops::i32_store(vm, 0, l42, 0u32, l39)?;
                        ops::i32_store(vm, 0, l42, 4u32, l41)?;
                        l43 = l42;
                        vm.set_mapped_i32(g_map, 0usize, l5)?;
                        return Ok(l43);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                l46 = s_i32_0;
                l47 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l47, l46) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                        l48 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l49, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l6, l49, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l51 = l6;
                                    l52 = 0i32;
                                    l53 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                    l54 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, l51)?;
                                    ops::i32_store8(vm, 0, l55, 4u32, l52)?;
                                    ops::i32_store8(vm, 0, l55, 5u32, l53)?;
                                    ops::i32_store(vm, 0, l55, 8u32, l54)?;
                                    l56 = l55;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                                    l58 = l57;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store(vm, 0, l59, 0u32, l56)?;
                                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                                    l60 = l59;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l60);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    'blk_13: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                            l62 = 1114112i64;
                                            l63 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l64 = s_i32_2;
                                            ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                            ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l61, 0i64, l64, host)?;
                                            l65 = 1114696i64;
                                            l66 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l67 = s_i32_1;
                                            ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                            ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l67, host)?;
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l68 = 1114112i64;
                                                    l69 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l70 = s_i32_2;
                                                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l61, 2i64, l70, host)?;
                                                    l71 = 1114723i64;
                                                    l72 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l73 = s_i32_1;
                                                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                                                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l73, host)?;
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
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l6, l49, host)?;
                            l74 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
                            'blk_16: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l75 = l74;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                    l77 = l76;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store(vm, 0, l78, 0u32, l75)?;
                                    ops::i32_store(vm, 0, l78, 4u32, l77)?;
                                    l79 = l78;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l79);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 5u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l80 = 1114112i64;
                                    l81 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l82 = s_i32_2;
                                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l61, 1i64, l82, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    l83 = s_i32_0;
                                    'blk_18: {
                                        if l3 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l83, l4, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l84 = l6;
                                            l85 = 1i32;
                                            vm.deduct_1(host)?;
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
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l91 = s_i32_0;
                                            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                            l92 = l91;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l93 = s_i32_0;
                                            ops::i32_store(vm, 0, l93, 0u32, l90)?;
                                            ops::i32_store(vm, 0, l93, 4u32, l92)?;
                                            l94 = l93;
                                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                                            return Ok(l94);
                                        } else {
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, l83, host)?;
                                } else {
                                }
                            }
                        }
                        vm.deduct_1(host)?;
                        l47 = ops::i32_add(l47, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l95 = l6;
    l96 = 1i32;
    l97 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    l99 = l98;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l100 = s_i32_0;
    ops::i32_store(vm, 0, l100, 0u32, l95)?;
    ops::i32_store8(vm, 0, l100, 4u32, l96)?;
    ops::i32_store8(vm, 0, l100, 5u32, l97)?;
    ops::i32_store(vm, 0, l100, 8u32, l99)?;
    l101 = l100;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l7, host)?;
    l102 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l103 = s_i32_0;
    ops::i32_store(vm, 0, l103, 0u32, l101)?;
    ops::i32_store(vm, 0, l103, 4u32, l102)?;
    l104 = l103;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l104);
    }

    #[inline(never)]
    pub fn f_9c00ecef3d58(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l4;
            l7 = 2i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 4u32, l7)?;
            ops::i32_store8(vm, 0, l12, 5u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l4;
            l15 = 0i32;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l14)?;
            ops::i32_store8(vm, 0, l21, 4u32, l15)?;
            ops::i32_store8(vm, 0, l21, 5u32, l16)?;
            ops::i32_store(vm, 0, l21, 8u32, l18)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = l4;
            l25 = 1i32;
            l26 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            l29 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l24)?;
            ops::i32_store8(vm, 0, l30, 4u32, l25)?;
            ops::i32_store8(vm, 0, l30, 5u32, l26)?;
            ops::i32_store(vm, 0, l30, 8u32, l28)?;
            ops::i32_store(vm, 0, l30, 12u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l33 = l4;
            l34 = 2i32;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l36, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l36, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l36, 32u32, 8079569213543292985i64)?;
            ops::i32_store8(vm, 0, l36, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l36, 41u32, 121i32)?;
            ops::i32_store8(vm, 0, l36, 42u32, 108i32)?;
            ops::i32_store8(vm, 0, l36, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l36, 44u32, 97i32)?;
            ops::i32_store8(vm, 0, l36, 45u32, 100i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l36, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l33)?;
            ops::i32_store8(vm, 0, l40, 4u32, l34)?;
            ops::i32_store8(vm, 0, l40, 5u32, l35)?;
            ops::i32_store(vm, 0, l40, 8u32, l37)?;
            ops::i32_store(vm, 0, l40, 12u32, l39)?;
            l41 = l40;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l41);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l42 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l42, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l43 = l4;
            l44 = 1i32;
            l45 = 0i32;
            l46 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l43)?;
            ops::i32_store8(vm, 0, l49, 4u32, l44)?;
            ops::i32_store8(vm, 0, l49, 5u32, l45)?;
            ops::i32_store(vm, 0, l49, 8u32, l46)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 12u32, l48)?;
            l50 = l49;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l50);
        } else {
        }
    }
    l51 = l1;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l52 = s_i32_2;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 16u32, l51)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, l42, l52, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l54 = l4;
            l55 = 2i32;
            l56 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l57 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l54)?;
            ops::i32_store8(vm, 0, l60, 4u32, l55)?;
            ops::i32_store8(vm, 0, l60, 5u32, l56)?;
            ops::i32_store(vm, 0, l60, 8u32, l57)?;
            ops::i32_store(vm, 0, l60, 12u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l61);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l62 = l4;
            l63 = 0i32;
            vm.deduct_1(host)?;
            l64 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l62)?;
            ops::i32_store8(vm, 0, l69, 4u32, l63)?;
            ops::i32_store8(vm, 0, l69, 5u32, l64)?;
            ops::i32_store(vm, 0, l69, 8u32, l66)?;
            ops::i32_store(vm, 0, l69, 12u32, l68)?;
            l70 = l69;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l70);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
    l71 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l71, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l72 = l4;
            l73 = 0i32;
            l74 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l72)?;
            ops::i32_store8(vm, 0, l79, 4u32, l73)?;
            ops::i32_store8(vm, 0, l79, 5u32, l74)?;
            ops::i32_store(vm, 0, l79, 8u32, l76)?;
            ops::i32_store(vm, 0, l79, 12u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l71, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l71, host)?;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l81 = l4;
            l82 = 1i32;
            l83 = 0i32;
            l84 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l81)?;
            ops::i32_store8(vm, 0, l87, 4u32, l82)?;
            ops::i32_store8(vm, 0, l87, 5u32, l83)?;
            ops::i32_store(vm, 0, l87, 8u32, l84)?;
            ops::i32_store(vm, 0, l87, 12u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l88);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l89 = 1114112i64;
            l90 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l91 = s_i32_2;
            ops::i64_store(vm, 0, l91, 0u32, l89)?;
            ops::i64_store(vm, 0, l91, 8u32, l90)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l71, 0i64, l91, host)?;
            l92 = 1114372i64;
            l93 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l94 = s_i32_1;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l94, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l95 = 1114112i64;
            l96 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l97 = s_i32_2;
            ops::i64_store(vm, 0, l97, 0u32, l95)?;
            ops::i64_store(vm, 0, l97, 8u32, l96)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l71, 0i64, l97, host)?;
            l98 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l4, l98, l2, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l100 = l99;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l100);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l101 = l4;
                    l102 = 1i32;
                    l103 = 0i32;
                    l104 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l107 = s_i32_0;
                    ops::i32_store(vm, 0, l107, 0u32, l101)?;
                    ops::i32_store8(vm, 0, l107, 4u32, l102)?;
                    ops::i32_store8(vm, 0, l107, 5u32, l103)?;
                    ops::i32_store(vm, 0, l107, 8u32, l104)?;
                    ops::i32_store(vm, 0, l107, 12u32, l106)?;
                    l108 = l107;
                    vm.deduct_1(host)?;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l108);
                } else {
                }
            }
        } else {
        }
    }
    l109 = l4;
    l110 = 0i32;
    l111 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l114 = s_i32_0;
    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
    l115 = l114;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l116 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l116, 0u32, l109)?;
    ops::i32_store8(vm, 0, l116, 4u32, l110)?;
    ops::i32_store8(vm, 0, l116, 5u32, l111)?;
    ops::i32_store(vm, 0, l116, 8u32, l113)?;
    ops::i32_store(vm, 0, l116, 12u32, l115)?;
    l117 = l116;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l117);
    }

    #[inline(never)]
    pub fn f_b3cfd8976ec4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 4708267568373264999i64)?;
            ops::i32_store8(vm, 0, l9, 40u32, 83i32)?;
            ops::i32_store8(vm, 0, l9, 41u32, 77i32)?;
            ops::i32_store8(vm, 0, l9, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l9, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 45u32, 100i32)?;
            ops::i32_store8(vm, 0, l9, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l2, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l13;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = l13;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 4708267568373264967i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 2334382411613228371i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7598543892943762281i64)?;
            ops::i64_store(vm, 0, l22, 40u32, 7955925892589447022i64)?;
            ops::i32_store8(vm, 0, l22, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l22, 49u32, 99i32)?;
            ops::i32_store8(vm, 0, l22, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l22, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l22, 52u32, 118i32)?;
            ops::i32_store8(vm, 0, l22, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l20)?;
            ops::i32_store8(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_2;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l26, 0i64, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 586i32) != 0 {
                    l30 = 1114112i64;
                    l31 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_2;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l26, 1i64, l32, host)?;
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
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l34 = l35;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l2, host)?;
    l36 = s_i32_0;
    l37 = l5;
    'blk_6: {
        if l33 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l38 = l13;
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l40, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l40, 32u32, 4708267568373264999i64)?;
                    ops::i32_store8(vm, 0, l40, 40u32, 83i32)?;
                    ops::i32_store8(vm, 0, l40, 41u32, 77i32)?;
                    ops::i32_store8(vm, 0, l40, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l41 = s_i32_1;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l41, 16u32, 7526395108282430574i64)?;
                    ops::i32_store8(vm, 0, l41, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l41, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l41, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l41, 27u32, 104i32)?;
                    ops::i32_store8(vm, 0, l41, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l41, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l41, 30u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l40, l41, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l43, 4u32, l39)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l13, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l46 = l13;
                    l47 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l51 = l13;
                    l52 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l53, 32u32, 7598807740088020512i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l54, 24u32, 100i32)?;
                    ops::i32_store8(vm, 0, l54, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l54, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l54, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l54, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l53, l54, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l55 = s_i32_1;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 8i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l55, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l55, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l57, 4u32, l52)?;
                    ops::i32_store(vm, 0, l57, 8u32, l56)?;
                    l58 = l57;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
            l34 = s_i32_0;
        } else {
            l59 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l60 = s_i32_2;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 16u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l13, l26, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l62 = l13;
                    l63 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l65, 4u32, l63)?;
                    ops::i32_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l66));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
            l34 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l34, l3, host)?;
    l67 = s_i32_0;
    l68 = l13;
    l69 = l67;
    l70 = l3;
    l71 = l36;
    l72 = l37;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    let __t0 = l68;
    let __t1 = l69;
    let __t2 = l70;
    let __t3 = l71;
    let __t4 = l72;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_b3cfd8976ec4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b3cfd8976ec4_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0e242a0a6101(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l45: i32 = 0i32;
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
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, 0i64, host)?;
    l4 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l7, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 53u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l13, host)?;
    l14 = s_i32_0;
    l15 = 1116720i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, l14, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = l3;
            l20 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l19)?;
            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = l3;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l26, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l26, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l26, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l26, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l26, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l26, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l27, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l27, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l27, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l27, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l27, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l27, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l26, l27, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l24)?;
            ops::i32_store8(vm, 0, l29, 4u32, l25)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l30);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
    l4 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l31 = l3;
            l32 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l33, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l33, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l33, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l33, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l33, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l33, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l34, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l34, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l34, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l34, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l34, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l34, 29u32, 116i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l31)?;
            ops::i32_store8(vm, 0, l36, 4u32, l32)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l37);
        } else {
        }
    }
    l38 = 0i32;
    l39 = 1114112i64;
    l40 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_2;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l41, host)?;
    l42 = 1114370i64;
    l43 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l44 = s_i32_1;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l44, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l38 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
            l4 = s_i64_0;
        } else {
        }
    }
    l45 = l1;
    l46 = l4;
    l47 = 1114112i64;
    l48 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_2;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l49, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l50, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l50, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, s_i32_1, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l52 = l3;
                    l53 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, l52)?;
                    ops::i32_store8(vm, 0, l55, 4u32, l53)?;
                    ops::i32_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l56);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            vm.deduct_1(host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    l45 = s_i32_0;
                    l46 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l45, l46, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
            l59 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l46, 0i64) != 0 {
                    vm.deduct_1(host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
            l60 = s_i32_0;
            l61 = l3;
            l62 = 0i32;
            vm.deduct_1(host)?;
            l63 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, l61)?;
            ops::i32_store8(vm, 0, l64, 4u32, l62)?;
            ops::i32_store(vm, 0, l64, 8u32, l63)?;
            l65 = l64;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l65);
        }
    }
    l57 = s_i32_0;
    'blk_12: {
        if l38 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l66 = 1114112i64;
                    l67 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_2;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l68, host)?;
                    l69 = 1114371i64;
                    l70 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_1;
                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l71, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l72 = l3;
                    l73 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l74, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l74, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l75, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l75, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l75, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l75, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l75, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l74, l75, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l76, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l76, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l76, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l76, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l76, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l76, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l76, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l76, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l76, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l76, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l76, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l77 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l72)?;
                    ops::i32_store8(vm, 0, l78, 4u32, l73)?;
                    ops::i32_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l79);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
            l4 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_15: {
        if ops::i64_ne(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l80 = l3;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l82, 40u32, 8243122676036563822i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 13i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l83, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l83, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l83, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l83, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l83, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l83, 28u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l82, l83, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l84 = s_i32_1;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l84, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l84, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l84, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l84, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l84, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l88 = 1114112i64;
            l89 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_2;
            ops::i64_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l57, 0i64, l90, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l91 = 1114112i64;
            l92 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l93 = s_i32_2;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l57, 0i64, l93, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l94 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l3, l94, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l96 = l3;
                    l97 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, l96)?;
                    ops::i32_store8(vm, 0, l99, 4u32, l97)?;
                    ops::i32_store(vm, 0, l99, 8u32, l98)?;
                    l100 = l99;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l100);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                    l101 = s_i32_0;
                    l102 = 1114112i64;
                    l103 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l104 = s_i32_2;
                    ops::i64_store(vm, 0, l104, 0u32, l102)?;
                    ops::i64_store(vm, 0, l104, 8u32, l103)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l101, 0i64, l104, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l105 = s_i32_0;
                    'blk_20: {
                        if ops::i32_ge_u(l105, 584i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l105, 593i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l105, 610i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l105, 627i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l105, 638i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_25: {
                                                        if ops::i32_eq(l105, 645i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_eq(l105, 646i32);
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
                    l106 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l106) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l101, host)?;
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
                            l57 = l101;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l57, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_2;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l3, l57, l107, host)?;
            l108 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l109 = l3;
                    l110 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l108, 8u32)?;
                    l111 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, l109)?;
                    ops::i32_store8(vm, 0, l112, 4u32, l110)?;
                    ops::i32_store(vm, 0, l112, 8u32, l111)?;
                    l113 = l112;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l113);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l108, 8u32)?;
            l57 = s_i32_0;
        } else {
        }
    }
    l114 = l3;
    l115 = 1i32;
    l116 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l117 = s_i32_0;
    ops::i32_store(vm, 0, l117, 0u32, l114)?;
    ops::i32_store8(vm, 0, l117, 4u32, l115)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l117, 8u32, l116)?;
    l118 = l117;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l118);
    }

    #[inline(never)]
    pub fn f_2fd404a2ce68(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 7165055622724282226i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8026294645344791925i64)?;
            ops::i32_store8(vm, 0, l8, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l8, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l8, 28u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7311705185018847347i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2334391151659087203i64)?;
            ops::i32_store8(vm, 0, l9, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l9, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 34u32, 107i32)?;
            ops::i32_store8(vm, 0, l9, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 37u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l4, 0i64, l15, host)?;
    l16 = s_i32_0;
    l18 = 1114753i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l16, l20, host)?;
    l17 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l17) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
            l21 = 8589934592i64;
            l22 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_1;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l23, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = 1114753i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, l16, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l28 = l3;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 5u32)?;
            vm.deduct_1(host)?;
            l17 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l17) != 0 {
            l33 = l3;
            l34 = 1i32;
            l35 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l33)?;
            ops::i32_store8(vm, 0, l36, 4u32, l34)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l38 = s_i32_0;
    l39 = 1114753i64;
    l40 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_1;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l38, l41, host)?;
    l42 = l4;
    l43 = 1i64;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l44 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l43, l44) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = ops::i64_le_u(l44, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l45 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l42, l43, l44, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        } else {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            s_i32_0 = l51;
        }
    }
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l53 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l38, l53, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l38, host)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l54, 0i64, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l3, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l58 = l3;
                    l59 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l57, 12u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l58)?;
                    ops::i32_store8(vm, 0, l61, 4u32, l59)?;
                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l62);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            l63 = s_i32_0;
            l64 = 0i64;
            s_i32_1 = ops::i32_load(vm, 0, l63, 4u32)?;
            'blk_11: {
                if ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l65 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l63, l64, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store8(vm, 0, l67, 0u32, l65)?;
                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                    s_i32_0 = l67;
                } else {
                    l68 = 0i32;
                    l69 = 0i64;
                    l70 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l68)?;
                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                    s_i32_0 = l73;
                }
            }
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l75, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l76 = l3;
                            l77 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 16i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 16i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l78, 16u32, 8026576111581163081i64)?;
                            ops::i64_store(vm, 0, l78, 24u32, 4909051611330737507i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                            l79 = s_i32_1;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l79, 16u32, 7597607967075475555i64)?;
                            ops::i32_store8(vm, 0, l79, 24u32, 110i32)?;
                            ops::i32_store8(vm, 0, l79, 25u32, 32i32)?;
                            ops::i32_store8(vm, 0, l79, 26u32, 101i32)?;
                            ops::i32_store8(vm, 0, l79, 27u32, 120i32)?;
                            ops::i32_store8(vm, 0, l79, 28u32, 99i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l78, l79, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l80 = s_i32_1;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 12i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l80, 16u32, 8386653723096802661i64)?;
                            ops::i32_store8(vm, 0, l80, 24u32, 105i32)?;
                            ops::i32_store8(vm, 0, l80, 25u32, 118i32)?;
                            ops::i32_store8(vm, 0, l80, 26u32, 101i32)?;
                            ops::i32_store8(vm, 0, l80, 27u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                            l81 = s_i32_2;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l81, 16u32, 5989897891209963888i64)?;
                            ops::i32_store8(vm, 0, l81, 24u32, 121i32)?;
                            ops::i32_store8(vm, 0, l81, 25u32, 115i32)?;
                            ops::i32_store8(vm, 0, l81, 26u32, 116i32)?;
                            ops::i32_store8(vm, 0, l81, 27u32, 101i32)?;
                            ops::i32_store8(vm, 0, l81, 28u32, 109i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l80, l81, host)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l82 = s_i32_2;
                            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                            ops::i32_store(vm, 0, l82, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l82, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l82, 16u32, 8295745345496966944i64)?;
                            ops::i32_store8(vm, 0, l82, 24u32, 110i32)?;
                            ops::i32_store8(vm, 0, l82, 25u32, 97i32)?;
                            ops::i32_store8(vm, 0, l82, 26u32, 112i32)?;
                            ops::i32_store8(vm, 0, l82, 27u32, 115i32)?;
                            ops::i32_store8(vm, 0, l82, 28u32, 104i32)?;
                            ops::i32_store8(vm, 0, l82, 29u32, 111i32)?;
                            ops::i32_store8(vm, 0, l82, 30u32, 116i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, l82, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l83 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l84 = s_i32_0;
                            ops::i32_store(vm, 0, l84, 0u32, l76)?;
                            ops::i32_store8(vm, 0, l84, 4u32, l77)?;
                            ops::i32_store(vm, 0, l84, 8u32, l83)?;
                            l85 = l84;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l85);
                        } else {
                        }
                    }
                } else {
                }
            }
            l86 = l4;
            s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
            l87 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l88 = ops::i64_extend_i32_u(s_i32_0);
            'blk_14: {
                if ops::i64_le_u(l87, l88) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l88, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l89 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l86, l87, l88, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l89)?;
                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                    s_i32_0 = l91;
                } else {
                    l92 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store8(vm, 0, l95, 0u32, l92)?;
                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                    s_i32_0 = l95;
                }
            }
            l96 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l97, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    s_i32_0 = l98;
                }
            }
            l4 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            'blk_17: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l99 = l3;
                    l100 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l101, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l101, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l101, 32u32, 8315162648046563419i64)?;
                    ops::i32_store8(vm, 0, l101, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l101, 41u32, 114i32)?;
                    ops::i32_store8(vm, 0, l101, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l101, 43u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l102 = s_i32_1;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l102, 16u32, 7955925802383534452i64)?;
                    ops::i32_store8(vm, 0, l102, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l102, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l102, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l102, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l102, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l101, l102, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l103 = s_i32_1;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l103, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l103, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l103, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l103, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l103, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l104 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, l99)?;
                    ops::i32_store8(vm, 0, l105, 4u32, l100)?;
                    ops::i32_store(vm, 0, l105, 8u32, l104)?;
                    l106 = l105;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l106);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                    l107 = s_i32_0;
                    l108 = l3;
                    l109 = 0i32;
                    l110 = l107;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l111, 4u32, l109)?;
                    ops::i32_store(vm, 0, l111, 8u32, l110)?;
                    l112 = l111;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l112);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_18: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l113 = l3;
            l114 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l115, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l115, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l115, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l115, 40u32, 8749489599638892137i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l116 = s_i32_1;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l116, 16u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l116, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l116, 25u32, 115i32)?;
            ops::i32_store8(vm, 0, l116, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l116, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l116, 28u32, 105i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l115, l116, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l117 = s_i32_1;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l117, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l117, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l117, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l117, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l118 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, l113)?;
            ops::i32_store8(vm, 0, l119, 4u32, l114)?;
            ops::i32_store(vm, 0, l119, 8u32, l118)?;
            l120 = l119;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l120);
        } else {
        }
    }
    l121 = l3;
    l122 = 1i32;
    l123 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l124 = s_i32_0;
    ops::i32_store(vm, 0, l124, 0u32, l121)?;
    ops::i32_store8(vm, 0, l124, 4u32, l122)?;
    ops::i32_store(vm, 0, l124, 8u32, l123)?;
    l125 = l124;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    vm.deduct_1(host)?;
    return Ok(l125);
    }

    #[inline(never)]
    pub fn f_4c06250276f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = 1114686i64;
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
            vm.set_mapped_i32(g_map, 0usize, l2)?;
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
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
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
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l27, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l28 = l7;
                                        l29 = 1i32;
                                        l30 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l31 = s_i32_0;
                                        ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                                        ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                                        l32 = l31;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                        l33 = s_i32_0;
                                        ops::i32_store(vm, 0, l33, 0u32, l28)?;
                                        ops::i32_store8(vm, 0, l33, 4u32, l29)?;
                                        ops::i32_store8(vm, 0, l33, 5u32, l30)?;
                                        ops::i32_store(vm, 0, l33, 8u32, l32)?;
                                        l34 = l33;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l34);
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
    l35 = l7;
    l36 = 1i32;
    l37 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, l35)?;
    ops::i32_store8(vm, 0, l40, 4u32, l36)?;
    ops::i32_store8(vm, 0, l40, 5u32, l37)?;
    ops::i32_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_a378c055f012(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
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
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 32i64;
            l5 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_1;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = 126i64;
                    l8 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l9 = s_i32_1;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    l10 = l0;
                    l11 = 1i32;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l17 = l0;
                    l18 = 1i32;
                    l19 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l17)?;
                    ops::i32_store8(vm, 0, l22, 4u32, l18)?;
                    ops::i32_store8(vm, 0, l22, 5u32, l19)?;
                    ops::i32_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l23);
                } else {
                }
            }
        } else {
        }
    }
    l24 = 1114698i64;
    l25 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_2;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = 1114112i64;
    l28 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l29 = s_i32_6;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, 1i32, l26, 1i32, l1, 0i32, l29, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l32 = l31;
            l33 = 0i32;
            l34 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l32)?;
            ops::i32_store8(vm, 0, l36, 4u32, l33)?;
            ops::i32_store8(vm, 0, l36, 5u32, l34)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l37);
        } else {
        }
    }
    l38 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
    l41 = s_i32_0;
    l42 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l42, l41) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
            l43 = s_i32_0;
            'blk_8: {
                s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l44 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l44, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        l45 = 1114695i64;
                        l46 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l47 = s_i32_2;
                        ops::i64_store(vm, 0, l47, 0u32, l45)?;
                        ops::i64_store(vm, 0, l47, 8u32, l46)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l31, l44, l47, 1i32, host)?;
                        l48 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                        l31 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l49 = l48;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l49);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
                        l50 = s_i32_0;
                        'blk_11: {
                            if ops::i32_eqz(l50) != 0 {
                                l51 = 1114720i64;
                                l52 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l53 = s_i32_2;
                                ops::i64_store(vm, 0, l53, 0u32, l51)?;
                                ops::i64_store(vm, 0, l53, 8u32, l52)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l31, l44, l53, 1i32, host)?;
                                l54 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                                l31 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
                                'blk_12: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l55 = l54;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l55);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l54, 5u32)?;
                                l50 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_13: {
                            if l50 != 0 {
                                l38 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l31, l44, host)?;
                                l56 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                l31 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
                                'blk_14: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l56, 5u32)?;
                                    }
                                }
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l57 = l56;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l57);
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
            l42 = ops::i32_add(l42, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l58 = l31;
    l59 = 1i32;
    l60 = ops::i32_eqz(l38);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    l62 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l63 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l63, 0u32, l58)?;
    ops::i32_store8(vm, 0, l63, 4u32, l59)?;
    ops::i32_store8(vm, 0, l63, 5u32, l60)?;
    ops::i32_store(vm, 0, l63, 8u32, l62)?;
    l64 = l63;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_3674b1816d48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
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
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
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
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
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
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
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
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(ops::i64_add(l4, 1i64), l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            l8 = 1114623i64;
            l9 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_1;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l10, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l11 = 1114112i64;
                    l12 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l13 = s_i32_2;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), l13, host)?;
                    l14 = 2228453i64;
                    l15 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_1;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l16, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l17)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l22);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l4, 2i64), host)?;
    l4 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l4, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l23 = 1114112i64;
            l24 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_2;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l25, host)?;
            l26 = 1114422i64;
            l27 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_1;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l28, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l29)?;
            ops::i32_store(vm, 0, l33, 4u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l34);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
    l4 = s_i64_0;
    'blk_6: {
        if ops::i64_lt_u(ops::i64_add(l4, 1i64), l3) != 0 {
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_2;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l37, host)?;
            l38 = 1114628i64;
            l39 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_1;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l40, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l41 = 1114112i64;
                    l42 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l43 = s_i32_2;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), l43, host)?;
                    l44 = 2228452i64;
                    l45 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_1;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l46, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l4 = ops::i64_add(l4, 2i64);
            'blk_9: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    l47 = 1114112i64;
                    l48 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_2;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l49, host)?;
                    l50 = 1114625i64;
                    l51 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_1;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l52, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l53 = s_i32_0;
    l54 = 0i32;
    l55 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l54)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            l4 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l4, l3) != 0 {
                    l55 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l56 = 1114112i64;
            l57 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_2;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l58, host)?;
            l59 = s_i32_0;
            l60 = 1114423i64;
            l61 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_1;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l59, l62, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    l54 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l63 = 1114625i64;
            l64 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l65 = s_i32_1;
            ops::i64_store(vm, 0, l65, 0u32, l63)?;
            ops::i64_store(vm, 0, l65, 8u32, l64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l59, l65, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
            'blk_16: {
                if ops::i64_ge_u(ops::i64_add(l4, 1i64), l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l66 = 1114112i64;
                    l67 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_2;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l68, host)?;
                    l69 = 1114623i64;
                    l70 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_1;
                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l71, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l72 = 1114112i64;
                            l73 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l74 = s_i32_2;
                            ops::i64_store(vm, 0, l74, 0u32, l72)?;
                            ops::i64_store(vm, 0, l74, 8u32, l73)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), l74, host)?;
                            l75 = 2228452i64;
                            l76 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l77 = s_i32_1;
                            ops::i64_store(vm, 0, l77, 0u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l77, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l55 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l4, 2i64), host)?;
            l78 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                    l79 = 1114376i64;
                    l80 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_1;
                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l81, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_20: {
                if s_i32_0 != 0 {
                    l55 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l78, 16u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l82 = s_i64_0;
            'blk_21: {
                if ops::i64_ge_u(l82, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l83 = 1114112i64;
                    l84 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l85 = s_i32_2;
                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l82, l85, host)?;
                    l86 = 1114624i64;
                    l87 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_1;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l88, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    l55 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l89 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
            l90 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
            l91 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
            l92 = s_i32_0;
            l93 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l93, l92) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l91, ops::i32_mul(l93, 4i32)), 0u32)?;
                    l94 = s_i32_0;
                    'blk_25: {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l94, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        l95 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                        'blk_26: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l95, 1u32)?;
                                l96 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l89, l96, host)?;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l95, 2u32)?;
                                l97 = s_i32_0;
                            }
                        }
                    }
                    l93 = ops::i32_add(l93, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l89, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l53, s_i32_1, host)?;
            l4 = ops::i64_add(l82, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l53, host)?;
    l98 = s_i32_0;
    'blk_27: {
        if l55 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l99 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            l102 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store8(vm, 0, l103, 0u32, l99)?;
            ops::i32_store(vm, 0, l103, 4u32, l101)?;
            ops::i64_store(vm, 0, l103, 8u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l104);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
    l4 = s_i64_0;
    'blk_29: {
        if ops::i64_ge_u(l4, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l105 = 1114112i64;
            l106 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_2;
            ops::i64_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l107, host)?;
            l108 = 1114624i64;
            l109 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l110 = s_i32_1;
            ops::i64_store(vm, 0, l110, 0u32, l108)?;
            ops::i64_store(vm, 0, l110, 8u32, l109)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l110, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l111 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l112 = s_i32_0;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            l113 = l112;
            l114 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_0;
            ops::i32_store8(vm, 0, l115, 0u32, l111)?;
            ops::i32_store(vm, 0, l115, 4u32, l113)?;
            ops::i64_store(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l116);
        } else {
        }
    }
    l117 = 1i32;
    l118 = l98;
    l119 = ops::i64_add(l4, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l120 = s_i32_0;
    ops::i32_store8(vm, 0, l120, 0u32, l117)?;
    ops::i32_store(vm, 0, l120, 4u32, l118)?;
    ops::i64_store(vm, 0, l120, 8u32, l119)?;
    l121 = l120;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l121);
    }

    #[inline(never)]
    pub fn f_e33758686eb1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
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
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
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
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l5 = s_i32_0;
    l6 = 1114623i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l8, host)?;
    l9 = 2228453i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l11, host)?;
    l12 = 1114422i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l15 = 1114628i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l17, host)?;
            l18 = 2228452i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l20, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l21 = 1114625i64;
            l22 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_1;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l23, host)?;
        } else {
        }
    }
    l24 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i64_gt_u(l24, 0i64) != 0 {
                    l25 = 1114625i64;
                    l26 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_1;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l27, host)?;
                } else {
                }
            }
            l28 = 1114623i64;
            l29 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_1;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l30, host)?;
            l31 = 2228452i64;
            l32 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l33, host)?;
            l34 = l0;
            l35 = l24;
            s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l36 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l34, l35, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                    s_i32_0 = l38;
                } else {
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l39)?;
                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                    s_i32_0 = l42;
                }
            }
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = l44;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    s_i32_0 = l45;
                }
            }
            l46 = s_i32_0;
            l47 = l1;
            l48 = l24;
            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l49 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l47, l48, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = 0i32;
                    l53 = 0i64;
                    l54 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l52)?;
                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                    s_i32_0 = l57;
                }
            }
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                    l59 = s_i32_0;
                    s_i32_0 = l59;
                } else {
                    l60 = 0i64;
                    l61 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    s_i32_0 = l62;
                }
            }
            l63 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 1i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l64 = 0i64;
                    l65 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_1;
                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l63, l66, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l63, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 2i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l67 = 0i64;
                            l68 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l69 = s_i32_1;
                            ops::i64_store(vm, 0, l69, 0u32, l67)?;
                            ops::i64_store(vm, 0, l69, 8u32, l68)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l63, l69, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l70 = 1114372i64;
                            l71 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l72 = s_i32_1;
                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l72, host)?;
                            l73 = 1114374i64;
                            l74 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l75 = s_i32_1;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l75, host)?;
                            l76 = 1114376i64;
                            vm.deduct_1(host)?;
                            l77 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l78 = s_i32_1;
                            ops::i64_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l78, host)?;
                            l79 = 1114375i64;
                            l80 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l81 = s_i32_1;
                            ops::i64_store(vm, 0, l81, 0u32, l79)?;
                            ops::i64_store(vm, 0, l81, 8u32, l80)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l81, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l63, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
                            l82 = 1114373i64;
                            l83 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l84 = s_i32_1;
                            ops::i64_store(vm, 0, l84, 0u32, l82)?;
                            ops::i64_store(vm, 0, l84, 8u32, l83)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l84, host)?;
                        } else {
                            l85 = 1114376i64;
                            l86 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l87 = s_i32_1;
                            ops::i64_store(vm, 0, l87, 0u32, l85)?;
                            ops::i64_store(vm, 0, l87, 8u32, l86)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l46, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l87, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l5, s_i32_1, host)?;
                        }
                    }
                }
            }
            l88 = 1114624i64;
            l89 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_1;
            ops::i64_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l90, host)?;
            vm.deduct_1(host)?;
            l24 = ops::i64_add(l24, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l91 = 1114423i64;
    l92 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l93 = s_i32_1;
    ops::i64_store(vm, 0, l93, 0u32, l91)?;
    ops::i64_store(vm, 0, l93, 8u32, l92)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l93, host)?;
    l94 = 1114624i64;
    l95 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l96 = s_i32_1;
    ops::i64_store(vm, 0, l96, 0u32, l94)?;
    ops::i64_store(vm, 0, l96, 8u32, l95)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l96, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l5, host)?;
    l97 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_91c64be17182(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l10, host)?;
                l11 = s_i32_0;
                l12 = 1114376i64;
                l13 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l14 = s_i32_0;
                ops::i64_store(vm, 0, l14, 0u32, l12)?;
                ops::i64_store(vm, 0, l14, 8u32, l13)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l11, host)?;
                l15 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l15, host)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l17 = l16;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l17);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l16, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l11, host)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l19 = l18;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l19);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l18, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, s_i32_1, host)?;
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l20 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l22 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l24 = l25;
    l26 = 0i32;
    l27 = 1i32;
    l28 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l29, 16u32, l26)?;
    ops::i32_store8(vm, 0, l29, 17u32, l27)?;
    ops::i32_store8(vm, 0, l29, 18u32, l28)?;
    l30 = l29;
    l31 = l30;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 1i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_8: {
                l36 = l21;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                l38 = s_i32_0;
                l39 = 0i32;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l39, l38) != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                        l40 = s_i32_0;
                        'blk_11: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l40, 1i32, l35, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l41, host)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l43 = l42;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l43);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                            l46 = s_i32_0;
                            l47 = 0i32;
                            'blk_13: {
                                'blk_14: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l47, l46) != 0 {
                                        break 'blk_13;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                                    l48 = s_i32_0;
                                    'blk_15: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, l48, host)?;
                                        l24 = s_i32_0;
                                    }
                                    l47 = ops::i32_add(l47, 1i32);
                                    continue 'blk_14;
                                    break 'blk_14;
                                }
                            }
                        }
                        l39 = ops::i32_add(l39, 1i32);
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                l49 = l23;
                s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                l50 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                l51 = s_i32_0;
                l52 = 0i32;
                'blk_16: {
                    'blk_17: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l52, l51) != 0 {
                            break 'blk_16;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l50, ops::i32_mul(l52, 4i32)), 0u32)?;
                        l53 = s_i32_0;
                        'blk_18: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l53, 2i32, l35, host)?;
                            l54 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l54, host)?;
                            l55 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                            'blk_19: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l56 = l55;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l56);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                            l57 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                            l59 = s_i32_0;
                            l60 = 0i32;
                            'blk_20: {
                                'blk_21: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l60, l59) != 0 {
                                        break 'blk_20;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l58, ops::i32_mul(l60, 4i32)), 0u32)?;
                                    l61 = s_i32_0;
                                    'blk_22: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, l61, host)?;
                                        l24 = s_i32_0;
                                    }
                                    l60 = ops::i32_add(l60, 1i32);
                                    continue 'blk_21;
                                    break 'blk_21;
                                }
                            }
                        }
                        l52 = ops::i32_add(l52, 1i32);
                        continue 'blk_17;
                        break 'blk_17;
                    }
                }
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l62 = s_i32_1;
                ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l62, 0i32, l35, host)?;
                l63 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l63, host)?;
                l64 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                'blk_23: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l65 = l64;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l65);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                l66 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
                l67 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                l68 = s_i32_0;
                l69 = 0i32;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l69, l68) != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l67, ops::i32_mul(l69, 4i32)), 0u32)?;
                        l70 = s_i32_0;
                        'blk_26: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, l70, host)?;
                            l24 = s_i32_0;
                        }
                        l69 = ops::i32_add(l69, 1i32);
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l71 = l3;
    l72 = 1i32;
    l73 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
    l75 = l74;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l71)?;
    ops::i32_store8(vm, 0, l76, 4u32, l72)?;
    ops::i32_store(vm, 0, l76, 8u32, l73)?;
    ops::i32_store(vm, 0, l76, 12u32, l75)?;
    l77 = l76;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l77);
    }

}
