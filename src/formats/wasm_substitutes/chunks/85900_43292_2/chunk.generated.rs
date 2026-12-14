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

//! Generated native Rust WebAssembly substitute chunk `85900_43292_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_fb1ad65b2f5b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l39: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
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
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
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
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l13, s_i32_2, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l2;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = l2;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l22, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l22, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l22, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l22, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l22, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l23, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l23, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l23, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l23, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l23, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l23, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l23, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l20)?;
            ops::i32_store8(vm, 0, l25, 4u32, l21)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            vm.deduct_1(host)?;
            l27 = l2;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l29, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l29, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l29, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l29, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l30, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l30, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l30, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l30, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l27)?;
            ops::i32_store8(vm, 0, l32, 4u32, l28)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l34 = 0i32;
    l35 = 1114112i64;
    l36 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_2;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l37, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    l38 = l1;
    l39 = l3;
    l40 = 1114112i64;
    l41 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_2;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l42, host)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l43, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l43, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l45 = l2;
                    l46 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l46)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l38 = s_i32_0;
                    l39 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l38, l39, host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l52 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l39, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l52, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
            l53 = s_i32_0;
            l54 = l2;
            l55 = 0i32;
            l56 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l54)?;
            ops::i32_store8(vm, 0, l57, 4u32, l55)?;
            ops::i32_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            return Ok(l58);
        }
    }
    l50 = s_i32_0;
    'blk_12: {
        if l34 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l59 = 1114112i64;
                    l60 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_2;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l61, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l62 = l2;
                    l63 = 0i32;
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
                    ops::i64_store(vm, 0, l65, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l65, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l65, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l65, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l65, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l65, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l65, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 31i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l66, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l66, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l66, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l66, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l66, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l66, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l66, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l66, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l66, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l66, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l63)?;
                    ops::i32_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    return Ok(l69);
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
            l70 = l2;
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l72, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l72, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l72, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l72, 40u32, 8243122676036563822i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l73 = s_i32_1;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l73, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l73, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l73, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l73, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l73, 28u32, 114i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l72, l73, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l74, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l74, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l74, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l74, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l74, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l74, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l74, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, l70)?;
            ops::i32_store8(vm, 0, l76, 4u32, l71)?;
            ops::i32_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            return Ok(l77);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l78 = 1114112i64;
            l79 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_2;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l50, 0i64, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l81 = 1114112i64;
            l82 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_2;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l50, 0i64, l83, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l84, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l86 = l2;
                    l87 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, l86)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l89, 4u32, l87)?;
                    ops::i32_store(vm, 0, l89, 8u32, l88)?;
                    l90 = l89;
                    return Ok(l90);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                    l91 = s_i32_0;
                    l92 = 1114112i64;
                    vm.deduct_1(host)?;
                    l93 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l94 = s_i32_2;
                    ops::i64_store(vm, 0, l94, 0u32, l92)?;
                    ops::i64_store(vm, 0, l94, 8u32, l93)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l91, 0i64, l94, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l95 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                    'blk_20: {
                        if ops::i32_ge_u(l95, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l95, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            'blk_22: {
                                if ops::i32_eq(l95, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                    'blk_23: {
                                        if ops::i32_eq(l95, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                            'blk_24: {
                                                if ops::i32_eq(l95, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                                    'blk_25: {
                                                        if ops::i32_eq(l95, s_i32_1) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eq(l95, s_i32_1);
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
                    l96 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l96) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l91, host)?;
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
                            l50 = l91;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l50, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l2, l50, l97, host)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l99 = l2;
                    l100 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, l99)?;
                    ops::i32_store8(vm, 0, l102, 4u32, l100)?;
                    ops::i32_store(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    return Ok(l103);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
            l50 = s_i32_0;
        } else {
        }
    }
    l104 = l2;
    l105 = 1i32;
    vm.deduct_1(host)?;
    l106 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, l104)?;
    ops::i32_store8(vm, 0, l107, 4u32, l105)?;
    ops::i32_store(vm, 0, l107, 8u32, l106)?;
    l108 = l107;
    return Ok(l108);
    }

    #[inline(never)]
    pub fn f_aff5cf9b4f39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, s_i32_1, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l16) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
            l17 = 8589934592i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l19, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l2, l15, s_i32_2, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l21 = l2;
                    l22 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 5u32)?;
            l16 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l16) != 0 {
            l26 = l2;
            l27 = 1i32;
            l28 = l3;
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
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l31 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l31, s_i32_1, host)?;
    l32 = l3;
    l33 = 1i64;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l34 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l33, l34) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
            s_i32_0 = ops::i64_le_u(l34, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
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
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l43 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l31, l43, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l31, host)?;
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l44, 0i64, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l46 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l2, s_i32_1, host)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l48 = l2;
                    l49 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store8(vm, 0, l51, 4u32, l49)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
            l53 = l3;
            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
            l54 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l55 = ops::i64_extend_i32_u(s_i32_0);
            'blk_11: {
                if ops::i64_le_u(l54, l55) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l55, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l56 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l53, l54, l55, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l56)?;
                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                    s_i32_0 = l58;
                } else {
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                    s_i32_0 = l62;
                }
            }
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l64, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    s_i32_0 = l65;
                }
            }
            l3 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l66 = l2;
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l68, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l68, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l68, 32u32, 8315162648046563419i64)?;
                    ops::i32_store8(vm, 0, l68, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l68, 41u32, 114i32)?;
                    ops::i32_store8(vm, 0, l68, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l68, 43u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l69, 16u32, 7955925802383534452i64)?;
                    ops::i32_store8(vm, 0, l69, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l69, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l69, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l69, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l69, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l68, l69, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l70 = s_i32_1;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l70, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l70, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l70, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l71 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l66)?;
                    ops::i32_store8(vm, 0, l72, 4u32, l67)?;
                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    return Ok(l73);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l74 = s_i32_0;
                    l75 = l2;
                    l76 = 0i32;
                    l77 = l74;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l75)?;
                    ops::i32_store8(vm, 0, l78, 4u32, l76)?;
                    ops::i32_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    return Ok(l79);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l80 = l2;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l82, 40u32, 8749489599638892137i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l83, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l83, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l83, 25u32, 115i32)?;
            ops::i32_store8(vm, 0, l83, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l83, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l83, 28u32, 105i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l82, l83, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l84 = s_i32_1;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l84, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l84, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            return Ok(l87);
        } else {
        }
    }
    l88 = l2;
    l89 = 1i32;
    l90 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, l88)?;
    ops::i32_store8(vm, 0, l91, 4u32, l89)?;
    ops::i32_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_b1fe8061a79c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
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
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 31i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = 127i64;
            l5 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_1;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = 159i64;
                    l8 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l9 = s_i32_1;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            return Ok(l10);
        } else {
        }
    }
    l11 = 173i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l13, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1536i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l17, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l18 = 1541i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l20, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            return Ok(l21);
        } else {
        }
    }
    l22 = 1564i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l24, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l25 = 1757i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l27, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l28 = 1807i64;
                    l29 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_1;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l30, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l31 = 2192i64;
                            l32 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l33 = s_i32_1;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l33, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l34 = 2193i64;
                                    l35 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l36 = s_i32_1;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l36, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l37 = 2274i64;
                                    l38 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l39 = s_i32_1;
                                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l39, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l40 = 6158i64;
                                            l41 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l42 = s_i32_1;
                                            ops::i64_store(vm, 0, l42, 0u32, l40)?;
                                            ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l42, host)?;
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
    'blk_13: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            return Ok(l43);
        } else {
        }
    }
    l44 = 8203i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l46, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l47 = 8207i64;
            l48 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_1;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l49, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    vm.deduct_1(host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l50 = 8234i64;
            l51 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_1;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l52, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l53 = 8238i64;
                    l54 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_1;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l55, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l56 = 8288i64;
                    l57 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l58 = s_i32_1;
                    ops::i64_store(vm, 0, l58, 0u32, l56)?;
                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l58, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l59 = 8303i64;
                            l60 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_1;
                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l61, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l62 = 1i32;
            return Ok(l62);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            return Ok(l63);
        } else {
        }
    }
    l64 = 57344i64;
    l65 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l66 = s_i32_1;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l66, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            l67 = 63743i64;
            l68 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l69 = s_i32_1;
            ops::i64_store(vm, 0, l69, 0u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l69, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l70 = 1i32;
            return Ok(l70);
        } else {
        }
    }
    l71 = 64976i64;
    l72 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l73, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l74 = 65007i64;
            l75 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l76 = s_i32_1;
            ops::i64_store(vm, 0, l76, 0u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l76, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            l77 = 1i32;
            return Ok(l77);
        } else {
        }
    }
    l78 = 65279i64;
    l79 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_1;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l80, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l81 = 65529i64;
            l82 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_1;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l83, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    l84 = 65531i64;
                    l85 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_1;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l86, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l87 = 1i32;
            return Ok(l87);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l0, host)?;
    'blk_29: {
        if ops::i64_ge_u(ops::i64_and(s_i64_0, 65535i64), 65534i64) != 0 {
            l88 = 1i32;
            return Ok(l88);
        } else {
        }
    }
    l89 = 69821i64;
    l90 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l91 = s_i32_1;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l91, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l92 = 69837i64;
            l93 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l94 = s_i32_1;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l94, host)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l95 = 78896i64;
                    l96 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l97 = s_i32_1;
                    ops::i64_store(vm, 0, l97, 0u32, l95)?;
                    ops::i64_store(vm, 0, l97, 8u32, l96)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l97, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            l98 = 78911i64;
                            l99 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l100 = s_i32_1;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l100, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_33: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l101 = 113824i64;
                            l102 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l103 = s_i32_1;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l103, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l104 = 113827i64;
                                    l105 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l106 = s_i32_1;
                                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l106, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_35: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l107 = 119155i64;
                                    l108 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l109 = s_i32_1;
                                    ops::i64_store(vm, 0, l109, 0u32, l107)?;
                                    ops::i64_store(vm, 0, l109, 8u32, l108)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l109, host)?;
                                    'blk_36: {
                                        if s_i32_0 != 0 {
                                            l110 = 119162i64;
                                            l111 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l112 = s_i32_1;
                                            ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                            ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l112, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_37: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l113 = 917505i64;
                                            l114 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l115 = s_i32_1;
                                            ops::i64_store(vm, 0, l115, 0u32, l113)?;
                                            ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l115, host)?;
                                            'blk_38: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l116 = 917536i64;
                                                    l117 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l118 = s_i32_1;
                                                    ops::i64_store(vm, 0, l118, 0u32, l116)?;
                                                    ops::i64_store(vm, 0, l118, 8u32, l117)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l118, host)?;
                                                    'blk_39: {
                                                        if s_i32_0 != 0 {
                                                            l119 = 917631i64;
                                                            l120 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l121 = s_i32_1;
                                                            ops::i64_store(vm, 0, l121, 0u32, l119)?;
                                                            ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l121, host)?;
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
                }
            }
        }
    }
    'blk_40: {
        if s_i32_0 != 0 {
            l122 = 1i32;
            return Ok(l122);
        } else {
        }
    }
    l123 = 983040i64;
    l124 = 0i64;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l125 = s_i32_1;
    ops::i64_store(vm, 0, l125, 0u32, l123)?;
    ops::i64_store(vm, 0, l125, 8u32, l124)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l125, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            l126 = 1048573i64;
            l127 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l128 = s_i32_1;
            ops::i64_store(vm, 0, l128, 0u32, l126)?;
            ops::i64_store(vm, 0, l128, 8u32, l127)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l128, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_42: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l129 = 1048576i64;
            l130 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l131 = s_i32_1;
            ops::i64_store(vm, 0, l131, 0u32, l129)?;
            ops::i64_store(vm, 0, l131, 8u32, l130)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l131, host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    l132 = 1114109i64;
                    l133 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l134 = s_i32_1;
                    ops::i64_store(vm, 0, l134, 0u32, l132)?;
                    ops::i64_store(vm, 0, l134, 8u32, l133)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l134, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l135 = s_i32_0;
    return Ok(l135);
    }

    #[inline(never)]
    pub fn f_a22b85ae0512(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, 0i32, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 67i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 33i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 1i64, 0i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 67i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_2a08715399ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, s_i32_2, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l3;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 4u32, l5)?;
            ops::i32_store8(vm, 0, l8, 5u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
            l14 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l15 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l15, host)?;
                        l16 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l17 = l3;
                                l18 = 0i32;
                                l19 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                                l20 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l21 = s_i32_0;
                                ops::i32_store(vm, 0, l21, 0u32, l17)?;
                                ops::i32_store8(vm, 0, l21, 4u32, l18)?;
                                ops::i32_store8(vm, 0, l21, 5u32, l19)?;
                                ops::i32_store(vm, 0, l21, 8u32, l20)?;
                                l22 = l21;
                                return Ok(l22);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l23 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l23, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l24 = l3;
                                        l25 = 1i32;
                                        l26 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l27 = s_i32_0;
                                        ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                        ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                        l28 = l27;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l29 = s_i32_0;
                                        ops::i32_store(vm, 0, l29, 0u32, l24)?;
                                        ops::i32_store8(vm, 0, l29, 4u32, l25)?;
                                        ops::i32_store8(vm, 0, l29, 5u32, l26)?;
                                        ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                        l30 = l29;
                                        return Ok(l30);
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
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l31 = l3;
    l32 = 1i32;
    l33 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    l35 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, l31)?;
    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
    ops::i32_store8(vm, 0, l36, 5u32, l33)?;
    ops::i32_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_169bfa658ff4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    l23 = 1114112i64;
    l24 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_6;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, 1i32, s_i32_2, 1i32, l1, 0i32, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = l27;
            l29 = 0i32;
            l30 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l28)?;
            ops::i32_store8(vm, 0, l32, 4u32, l29)?;
            ops::i32_store8(vm, 0, l32, 5u32, l30)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    l34 = 0i32;
    l35 = 0i32;
    l36 = 0i32;
    l37 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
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
                        s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l27, l43, s_i32_2, 1i32, host)?;
                        l44 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l45 = l44;
                                return Ok(l45);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
                        l46 = s_i32_0;
                        'blk_11: {
                            if ops::i32_eqz(l46) != 0 {
                                s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l27, l43, s_i32_2, 1i32, host)?;
                                l47 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                                'blk_12: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l48 = l47;
                                        return Ok(l48);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l47, 5u32)?;
                                l46 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_13: {
                            if l46 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l27, s_i32_1, host)?;
                                l49 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                                'blk_14: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l50 = l49;
                                        return Ok(l50);
                                    } else {
                                    }
                                }
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l27, l43, host)?;
                                l51 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                                'blk_15: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l52 = l51;
                                        return Ok(l52);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l49, 5u32)?;
                                'blk_16: {
                                    if s_i32_0 != 0 {
                                        l36 = 1i32;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l51, 5u32)?;
                                        'blk_17: {
                                            if s_i32_0 != 0 {
                                                l37 = 1i32;
                                            } else {
                                            }
                                        }
                                    } else {
                                        l34 = 1i32;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l51, 5u32)?;
                                        'blk_18: {
                                            if s_i32_0 != 0 {
                                                l35 = 1i32;
                                            } else {
                                            }
                                        }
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
    'blk_19: {
        if l34 != 0 {
            s_i32_0 = l35;
        } else {
            'blk_20: {
                if l36 != 0 {
                    s_i32_0 = l37;
                } else {
                    s_i32_0 = 1i32;
                }
            }
        }
    }
    l53 = s_i32_0;
    l54 = l27;
    l55 = 1i32;
    l56 = l53;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, l54)?;
    ops::i32_store8(vm, 0, l59, 4u32, l55)?;
    ops::i32_store8(vm, 0, l59, 5u32, l56)?;
    ops::i32_store(vm, 0, l59, 8u32, l58)?;
    vm.deduct_1(host)?;
    l60 = l59;
    return Ok(l60);
    }

    #[inline(never)]
    pub fn f_479644712411(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l1;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l4 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_991400c9c88c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l4, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l4, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l4, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l4, 40u32, 8389754633415958644i64)?;
            ops::i32_store8(vm, 0, l4, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l4, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l4, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l4, 51u32, 100i32)?;
            ops::i32_store8(vm, 0, l4, 52u32, 101i32)?;
            ops::i32_store8(vm, 0, l4, 53u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l5 = s_i32_1;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 7152877766753403977i64)?;
            ops::i32_store8(vm, 0, l5, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l5, 25u32, 54i32)?;
            ops::i32_store8(vm, 0, l5, 26u32, 52i32)?;
            ops::i32_store8(vm, 0, l5, 27u32, 49i32)?;
            ops::i32_store8(vm, 0, l5, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
            l6 = s_i32_1;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 7166182913848797552i64)?;
            ops::i32_store8(vm, 0, l6, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l6, 25u32, 105i32)?;
            ops::i32_store8(vm, 0, l6, 26u32, 112i32)?;
            ops::i32_store8(vm, 0, l6, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l6, 28u32, 105i32)?;
            ops::i32_store8(vm, 0, l6, 29u32, 111i32)?;
            ops::i32_store8(vm, 0, l6, 30u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l2)?;
            ops::i32_store8(vm, 0, l8, 4u32, l3)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l11;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l12)?;
            ops::i32_store8(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l17 = l11;
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 58i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 8223700941521445187i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 4909035153133630309i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 7597607967075475555i64)?;
            ops::i64_store(vm, 0, l19, 40u32, 8317701428867047534i64)?;
            ops::i64_store(vm, 0, l19, 48u32, 8101242494674608244i64)?;
            ops::i32_store8(vm, 0, l19, 56u32, 116i32)?;
            ops::i32_store8(vm, 0, l19, 57u32, 121i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l20, 16u32, 2336635332503098144i64)?;
            ops::i32_store8(vm, 0, l20, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l20, 25u32, 114i32)?;
            ops::i32_store8(vm, 0, l20, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l20, 27u32, 112i32)?;
            ops::i32_store8(vm, 0, l20, 28u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l19, l20, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l17)?;
            ops::i32_store8(vm, 0, l22, 4u32, l18)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l24 = s_i32_0;
    l25 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
    'blk_4: {
        if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l26 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l24, l25, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l26)?;
            ops::i32_store(vm, 0, l28, 4u32, l27)?;
            s_i32_0 = l28;
        } else {
            l29 = 0i32;
            l30 = 0i64;
            l31 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l29)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            s_i32_0 = l34;
        }
    }
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, l36, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l37 = l11;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l39, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 8389754676633104196i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 2333783937990094880i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 7305815396252202038i64)?;
                    ops::i32_store8(vm, 0, l39, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l39, 41u32, 100i32)?;
                    ops::i32_store8(vm, 0, l39, 42u32, 115i32)?;
                    ops::i32_store8(vm, 0, l39, 43u32, 32i32)?;
                    ops::i32_store8(vm, 0, l39, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l39, 45u32, 99i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 7956013501170215284i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l40, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l40, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l40, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 28u32, 83i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l39, l40, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l41 = s_i32_1;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l41, 16u32, 8243593297150636921i64)?;
                    ops::i64_store(vm, 0, l41, 24u32, 8097875045732872289i64)?;
                    ops::i32_store8(vm, 0, l41, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l41, 33u32, 104i32)?;
                    ops::i32_store8(vm, 0, l41, 34u32, 111i32)?;
                    ops::i32_store8(vm, 0, l41, 35u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l41, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l37)?;
                    ops::i32_store8(vm, 0, l43, 4u32, l38)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l36, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l45 = l11;
                    l46 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l46)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    return Ok(l50);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 12u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l51 = l11;
            l52 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, l51)?;
            ops::i32_store8(vm, 0, l55, 4u32, l52)?;
            ops::i32_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            return Ok(l56);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l57 = l11;
    l58 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l59 = s_i32_0;
    vm.memory_copy(0, 0, l59, l57, 20i32, host)?;
    ops::i32_store8(vm, 0, l59, 12u32, l58)?;
    l60 = l59;
    l61 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l62 = s_i32_0;
    vm.memory_copy(0, 0, l62, l60, 20i32, host)?;
    ops::i32_store(vm, 0, l62, 16u32, l61)?;
    l63 = l62;
    l64 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l65 = s_i32_0;
    vm.memory_copy(0, 0, l65, l63, 20i32, host)?;
    ops::i32_store8(vm, 0, l65, 4u32, l64)?;
    l66 = l65;
    l67 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l68 = s_i32_0;
    vm.memory_copy(0, 0, l68, l66, 20i32, host)?;
    ops::i32_store(vm, 0, l68, 8u32, l67)?;
    l69 = l68;
    l70 = l69;
    l71 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    l73 = l72;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l74 = s_i32_0;
    ops::i32_store(vm, 0, l74, 0u32, l70)?;
    ops::i32_store8(vm, 0, l74, 4u32, l71)?;
    ops::i32_store(vm, 0, l74, 8u32, l73)?;
    l75 = l74;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_9817a965a0ec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_0;
    vm.memory_copy(0, 0, l4, l2, 20i32, host)?;
    ops::i32_store(vm, 0, l4, 0u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_57c4332010ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 2i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l4 = 3i32;
            return Ok(l4);
        } else {
        }
    }
    l5 = 4294967296i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l7, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l8 = 4i32;
            return Ok(l8);
        } else {
        }
    }
    l9 = 0i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_d6d3663193d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 2i32;
            return Ok(l4);
        } else {
        }
    }
    l5 = 3i32;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_d2e5a2e0c73c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 4i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, 32i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, 32i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            l7 = s_i32_0;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_f4a049ef03de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_923a34374298(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l2)?;
            ops::i32_store(vm, 0, l15, 4u32, l6)?;
            ops::i32_store(vm, 0, l15, 8u32, l10)?;
            ops::i32_store(vm, 0, l15, 12u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l1, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = 0i32;
            l19 = 1114112i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            l23 = 1114112i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l18)?;
            ops::i32_store(vm, 0, l31, 4u32, l22)?;
            ops::i32_store(vm, 0, l31, 8u32, l26)?;
            ops::i32_store(vm, 0, l31, 12u32, l30)?;
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l17, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l34 = 0i32;
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            l39 = 1114112i64;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            l43 = 1114112i64;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l34)?;
            ops::i32_store(vm, 0, l47, 4u32, l38)?;
            ops::i32_store(vm, 0, l47, 8u32, l42)?;
            ops::i32_store(vm, 0, l47, 12u32, l46)?;
            l48 = l47;
            return Ok(l48);
        } else {
        }
    }
    l49 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store8(vm, 0, l53, 0u32, l49)?;
    ops::i32_store(vm, 0, l53, 4u32, l50)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l53, 8u32, l51)?;
    ops::i32_store(vm, 0, l53, 12u32, l52)?;
    l54 = l53;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_c6dd5446e084(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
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
    let mut l102: i64 = 0i64;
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
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, l5)?;
    ops::i32_store(vm, 0, l10, 4u32, l9)?;
    l11 = l10;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l12 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l12) != 0 {
            l13 = 0i32;
            l14 = l11;
            l15 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    l18 = 1114112i64;
    l19 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l20, host)?;
    l21 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l22 = ops::i64_add(l1, 1i64);
            'blk_3: {
                if ops::i64_ge_u(l22, l12) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = 1114112i64;
                    l24 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_2;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l22, l25, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l26 = 0i32;
                    l27 = l11;
                    l28 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    return Ok(l30);
                } else {
                }
            }
            l22 = ops::i64_add(l22, 1i64);
            l31 = 0i32;
            'blk_5: {
                if ops::i64_lt_u(l22, l12) != 0 {
                    l32 = 1114112i64;
                    l33 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_2;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l22, l34, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l31 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l22, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 0i32;
                    l37 = l11;
                    l38 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l36)?;
                    ops::i32_store(vm, 0, l39, 4u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    return Ok(l40);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l35, 16u32)?;
            l22 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l41 = s_i32_0;
            'blk_8: {
                if l31 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l41, host)?;
                    l42 = 1i64;
                    l43 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_1;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l44, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l45, host)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l46 = 0i32;
                            l47 = l11;
                            l48 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store8(vm, 0, l49, 0u32, l46)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l49, 4u32, l47)?;
                            ops::i64_store(vm, 0, l49, 8u32, l48)?;
                            l50 = l49;
                            return Ok(l50);
                        } else {
                        }
                    }
                    l41 = l45;
                } else {
                }
            }
            l51 = 0i32;
            'blk_10: {
                if ops::i64_lt_u(l22, l12) != 0 {
                    l52 = 1114112i64;
                    vm.deduct_1(host)?;
                    l53 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l54 = s_i32_2;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l22, l54, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l51 = 1i32;
                    vm.deduct_1(host)?;
                    l22 = ops::i64_add(l22, 1i64);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l22, host)?;
            vm.deduct_1(host)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = 0i32;
                    l57 = l11;
                    l58 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l56)?;
                    ops::i32_store(vm, 0, l59, 4u32, l57)?;
                    ops::i64_store(vm, 0, l59, 8u32, l58)?;
                    l60 = l59;
                    return Ok(l60);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l55, 16u32)?;
            l22 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l61 = s_i32_0;
            'blk_13: {
                if l51 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l61, host)?;
                    l62 = 0i64;
                    l63 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l64 = s_i32_1;
                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l64, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l65 = 0i32;
                            l66 = l11;
                            l67 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store8(vm, 0, l68, 0u32, l65)?;
                            ops::i32_store(vm, 0, l68, 4u32, l66)?;
                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                            l69 = l68;
                            return Ok(l69);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l61, host)?;
                    l70 = 1i64;
                    l71 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l72 = s_i32_1;
                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l72, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l73 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l73, l61, host)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l74 = 0i32;
                            l75 = l11;
                            l76 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l74)?;
                            ops::i32_store(vm, 0, l77, 4u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            return Ok(l78);
                        } else {
                        }
                    }
                    l61 = l73;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l61, host)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l79 = 0i32;
                    l80 = l11;
                    l81 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l79)?;
                    ops::i32_store(vm, 0, l82, 4u32, l80)?;
                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                    l83 = l82;
                    return Ok(l83);
                } else {
                }
            }
            l84 = 1i32;
            l85 = l41;
            l86 = l61;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l85)?;
            ops::i32_store(vm, 0, l87, 4u32, l86)?;
            l88 = l87;
            l89 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store8(vm, 0, l90, 0u32, l84)?;
            ops::i32_store(vm, 0, l90, 4u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            return Ok(l91);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, s_i32_1, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l92 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l92, host)?;
            l93 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l94 = 0i32;
                    l95 = l11;
                    l96 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store8(vm, 0, l97, 0u32, l94)?;
                    ops::i32_store(vm, 0, l97, 4u32, l95)?;
                    ops::i64_store(vm, 0, l97, 8u32, l96)?;
                    l98 = l97;
                    return Ok(l98);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l93, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l100 = 0i32;
                    l101 = l11;
                    l102 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store8(vm, 0, l103, 0u32, l100)?;
                    ops::i32_store(vm, 0, l103, 4u32, l101)?;
                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                    l104 = l103;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l99, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l105 = 0i32;
                    l106 = l11;
                    l107 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store8(vm, 0, l108, 0u32, l105)?;
                    ops::i32_store(vm, 0, l108, 4u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    l109 = l108;
                    return Ok(l109);
                } else {
                }
            }
            l110 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            l112 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l111)?;
            ops::i32_store(vm, 0, l113, 4u32, l112)?;
            l114 = l113;
            s_i64_0 = ops::i64_load(vm, 0, l99, 16u32)?;
            l115 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store8(vm, 0, l116, 0u32, l110)?;
            ops::i32_store(vm, 0, l116, 4u32, l114)?;
            ops::i64_store(vm, 0, l116, 8u32, l115)?;
            l117 = l116;
            return Ok(l117);
        } else {
        }
    }
    l118 = 0i32;
    l119 = l11;
    l120 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l121 = s_i32_0;
    ops::i32_store8(vm, 0, l121, 0u32, l118)?;
    ops::i32_store(vm, 0, l121, 4u32, l119)?;
    ops::i64_store(vm, 0, l121, 8u32, l120)?;
    l122 = l121;
    return Ok(l122);
    }

    #[inline(never)]
    pub fn f_e1b602fcbb4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i32;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l16 = s_i32_0;
    ops::i32_store8(vm, 0, l16, 0u32, l1)?;
    ops::i32_store(vm, 0, l16, 4u32, l5)?;
    ops::i32_store(vm, 0, l16, 8u32, l9)?;
    ops::i32_store(vm, 0, l16, 12u32, l13)?;
    ops::i32_store(vm, 0, l16, 16u32, l15)?;
    l17 = l16;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l18 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l18, 5i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l19 = 1114112i64;
            l20 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_2;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l21, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l22 = l17;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 8u32)?;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l24 = l17;
            return Ok(l24);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l23, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l26 = l17;
            return Ok(l26);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l25, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = l17;
            return Ok(l28);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l27, 16u32)?;
    l29 = s_i64_0;
    'blk_7: {
        if ops::i64_ge_u(l29, l18) != 0 {
            l30 = l17;
            return Ok(l30);
        } else {
        }
    }
    l31 = 1114112i64;
    l32 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l33 = s_i32_2;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l29, l33, host)?;
    l34 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l34, s_i32_1, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l29 = ops::i64_add(l29, 1i64);
            'blk_9: {
                if ops::i64_ge_u(l29, l18) != 0 {
                    l35 = l17;
                    return Ok(l35);
                } else {
                }
            }
            l36 = 1114112i64;
            l37 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_2;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l29, l38, host)?;
            l39 = s_i32_0;
            l29 = ops::i64_add(l29, 1i64);
            l40 = ops::i64_sub(l18, 1i64);
            'blk_10: {
                if ops::i64_ge_u(l29, l40) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l41 = 1114112i64;
                    l42 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l43 = s_i32_2;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l40, l43, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            vm.deduct_1(host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l44 = l17;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l39, s_i32_1, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 8i64, host)?;
            l46 = s_i32_0;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l29, l40)) != 0 {
                        break 'blk_12;
                    }
                    l47 = 1114112i64;
                    l48 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_2;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l29, l49, host)?;
                    l50 = s_i32_0;
                    'blk_14: {
                        if l45 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l50, s_i32_1, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l50, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l29, host)?;
                            l51 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l52 = l17;
                                    return Ok(l52);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l51, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l46, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l51, 8u32)?;
                            l29 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l29, host)?;
                            l53 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                            'blk_18: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 8u32)?;
                                    'blk_19: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                }
                            }
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l54 = l17;
                                    return Ok(l54);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                            l55 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                            l56 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l57 = s_i32_1;
                            ops::i32_store(vm, 0, l57, 0u32, l55)?;
                            ops::i32_store(vm, 0, l57, 4u32, l56)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l46, l57, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
                            l29 = s_i64_0;
                        }
                    }
                    'blk_22: {
                        if ops::i64_gt_u(l29, l40) != 0 {
                            l58 = l17;
                            return Ok(l58);
                        } else {
                        }
                    }
                    'blk_23: {
                        if ops::i64_lt_u(l29, l40) != 0 {
                            l59 = 1114112i64;
                            l60 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_2;
                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l29, l61, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_24: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l62 = l17;
                                    return Ok(l62);
                                } else {
                                }
                            }
                            l29 = ops::i64_add(l29, 1i64);
                            'blk_25: {
                                if ops::i64_ge_u(l29, l40) != 0 {
                                    l63 = l17;
                                    return Ok(l63);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l46, host)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
            'blk_26: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l65 = l17;
                    return Ok(l65);
                } else {
                }
            }
            l66 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l69 = s_i32_0;
            l70 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l66)?;
            ops::i32_store(vm, 0, l71, 4u32, l67)?;
            ops::i32_store(vm, 0, l71, 8u32, l68)?;
            ops::i32_store(vm, 0, l71, 12u32, l69)?;
            ops::i32_store(vm, 0, l71, 16u32, l70)?;
            l72 = l71;
            return Ok(l72);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l34, s_i32_1, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l34, s_i32_1, host)?;
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l29, host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
            'blk_29: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l73, 8u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, l18);
                }
            }
            'blk_30: {
                if s_i32_0 != 0 {
                    l74 = l17;
                    return Ok(l74);
                } else {
                }
            }
            l75 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
            l77 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l78 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l79 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 16u32, l79)?;
            l81 = l80;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l75)?;
            ops::i32_store(vm, 0, l82, 4u32, l76)?;
            ops::i32_store(vm, 0, l82, 8u32, l77)?;
            ops::i32_store(vm, 0, l82, 12u32, l78)?;
            ops::i32_store(vm, 0, l82, 16u32, l81)?;
            l83 = l82;
            return Ok(l83);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l29, host)?;
    l84 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
    'blk_31: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l84, 16u32)?;
            s_i32_0 = ops::i64_ne(s_i64_0, l18);
        }
    }
    'blk_32: {
        if s_i32_0 != 0 {
            l85 = l17;
            return Ok(l85);
        } else {
        }
    }
    l86 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    l87 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
    l90 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, l90)?;
    ops::i32_store(vm, 0, l92, 4u32, l91)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l94, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l94, 16u32, l93)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l96 = s_i32_0;
    ops::i32_store8(vm, 0, l96, 0u32, l86)?;
    ops::i32_store(vm, 0, l96, 4u32, l87)?;
    ops::i32_store(vm, 0, l96, 8u32, l88)?;
    ops::i32_store(vm, 0, l96, 12u32, l89)?;
    ops::i32_store(vm, 0, l96, 16u32, l95)?;
    l97 = l96;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_51d1bf31f773(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            l2 = s_i32_0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            l4 = s_i32_0;
            return Ok(l4);
        } else {
        }
    }
    l5 = 0i32;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_ce8c9f409a1e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 2i32, host)?;
    'blk_2: {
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
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 3i32, host)?;
    'blk_3: {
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
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l1, 3i32, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l26 = l24;
            l27 = 0i32;
            l28 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l26)?;
            ops::i32_store8(vm, 0, l30, 4u32, l27)?;
            ops::i32_store8(vm, 0, l30, 5u32, l28)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l24, l1, 2i32, host)?;
            l24 = s_i32_0;
            l32 = l24;
            l33 = 1i32;
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l32)?;
            ops::i32_store8(vm, 0, l37, 4u32, l33)?;
            ops::i32_store8(vm, 0, l37, 5u32, l34)?;
            ops::i32_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l40 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    vm.deduct_1(host)?;
    l41 = s_i32_1;
    l42 = l40;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l43, 16u32, l41)?;
    ops::i32_store(vm, 0, l43, 20u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l43, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l45 = l24;
            l46 = 0i32;
            l47 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l45)?;
            ops::i32_store8(vm, 0, l49, 4u32, l46)?;
            ops::i32_store8(vm, 0, l49, 5u32, l47)?;
            ops::i32_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
    l53 = s_i32_0;
    l54 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l54, l53) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l52, ops::i32_mul(l54, 4i32)), 0u32)?;
            l55 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                l56 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l56, l1, host)?;
                'blk_10: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        l57 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                        'blk_11: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l57, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l40, host)?;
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
                                vm.enter_call()?;
                                let __call_res = Self::f_ce8c9f409a1e(vm, dispatch, g_map, c_map, l24, l56, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                l58 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                                l24 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                                'blk_14: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l59 = l58;
                                        return Ok(l59);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l58, 5u32)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l24, l1, 2i32, host)?;
                                        l24 = s_i32_0;
                                        l60 = l24;
                                        l61 = 1i32;
                                        l62 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l63 = s_i32_0;
                                        ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                        ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                        l64 = l63;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l65 = s_i32_0;
                                        ops::i32_store(vm, 0, l65, 0u32, l60)?;
                                        ops::i32_store8(vm, 0, l65, 4u32, l61)?;
                                        ops::i32_store8(vm, 0, l65, 5u32, l62)?;
                                        ops::i32_store(vm, 0, l65, 8u32, l64)?;
                                        l66 = l65;
                                        return Ok(l66);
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
            l54 = ops::i32_add(l54, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    l67 = s_i32_1;
    l68 = l40;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l69 = s_i32_1;
    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
    ops::i32_store(vm, 0, l69, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l69, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l69, 16u32, l67)?;
    ops::i32_store(vm, 0, l69, 20u32, l68)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l69, host)?;
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 4u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l71 = l24;
            l72 = 0i32;
            l73 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l70, 12u32)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l71)?;
            ops::i32_store8(vm, 0, l75, 4u32, l72)?;
            ops::i32_store8(vm, 0, l75, 5u32, l73)?;
            ops::i32_store(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            return Ok(l76);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l70, 8u32)?;
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
    l79 = s_i32_0;
    l80 = 0i32;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l80, l79) != 0 {
                break 'blk_17;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l78, ops::i32_mul(l80, 4i32)), 0u32)?;
            l81 = s_i32_0;
            'blk_19: {
                s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                l82 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l82, l1, host)?;
                'blk_20: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        l83 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                'blk_22: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                        'blk_23: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l83, 12u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l40, host)?;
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
                        'blk_24: {
                            if s_i32_0 != 0 {
                                vm.enter_call()?;
                                let __call_res = Self::f_ce8c9f409a1e(vm, dispatch, g_map, c_map, l24, l82, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                l84 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                                l24 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                                'blk_25: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l85 = l84;
                                        return Ok(l85);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l84, 5u32)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l24, l1, 2i32, host)?;
                                        l24 = s_i32_0;
                                        l86 = l24;
                                        l87 = 1i32;
                                        l88 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l89 = s_i32_0;
                                        ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                        ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                        l90 = l89;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l91 = s_i32_0;
                                        ops::i32_store(vm, 0, l91, 0u32, l86)?;
                                        ops::i32_store8(vm, 0, l91, 4u32, l87)?;
                                        ops::i32_store8(vm, 0, l91, 5u32, l88)?;
                                        ops::i32_store(vm, 0, l91, 8u32, l90)?;
                                        l92 = l91;
                                        return Ok(l92);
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
            l80 = ops::i32_add(l80, 1i32);
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l39, host)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 8u32)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 12u32)?;
            l96 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l94, s_i32_1, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l95, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_29: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l95, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ce8c9f409a1e(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l97 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                    'blk_30: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l98 = l97;
                            return Ok(l98);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 5u32)?;
                    'blk_31: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l24, l1, 2i32, host)?;
                            l24 = s_i32_0;
                            l99 = l24;
                            l100 = 1i32;
                            l101 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, l99)?;
                            ops::i32_store8(vm, 0, l104, 4u32, l100)?;
                            ops::i32_store8(vm, 0, l104, 5u32, l101)?;
                            ops::i32_store(vm, 0, l104, 8u32, l103)?;
                            l105 = l104;
                            return Ok(l105);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l94, s_i32_1, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l96, s_i32_1, host)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l95, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_34: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l95, host)?;
                            l106 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l106, host)?;
                            l107 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
                            l24 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
                            'blk_35: {
                                if s_i32_0 != 0 {
                                    l108 = l24;
                                    l109 = 0i32;
                                    l110 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                                    l111 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, l108)?;
                                    ops::i32_store8(vm, 0, l112, 4u32, l109)?;
                                    ops::i32_store8(vm, 0, l112, 5u32, l110)?;
                                    ops::i32_store(vm, 0, l112, 8u32, l111)?;
                                    l113 = l112;
                                    return Ok(l113);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_ce8c9f409a1e(vm, dispatch, g_map, c_map, l24, l106, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l114 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l114, 0u32)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 4u32)?;
                                    'blk_38: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l115 = l114;
                                            return Ok(l115);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 5u32)?;
                                    vm.deduct_1(host)?;
                                    'blk_39: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l24, l1, 2i32, host)?;
                                            l24 = s_i32_0;
                                            l116 = l24;
                                            l117 = 1i32;
                                            l118 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l119 = s_i32_0;
                                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                            l120 = l119;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l121 = s_i32_0;
                                            ops::i32_store(vm, 0, l121, 0u32, l116)?;
                                            ops::i32_store8(vm, 0, l121, 4u32, l117)?;
                                            ops::i32_store8(vm, 0, l121, 5u32, l118)?;
                                            ops::i32_store(vm, 0, l121, 8u32, l120)?;
                                            l122 = l121;
                                            return Ok(l122);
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
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l24, l1, 1i32, host)?;
    l24 = s_i32_0;
    l123 = l24;
    l124 = 1i32;
    l125 = 1i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
    l127 = l126;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l128 = s_i32_0;
    ops::i32_store(vm, 0, l128, 0u32, l123)?;
    ops::i32_store8(vm, 0, l128, 4u32, l124)?;
    ops::i32_store8(vm, 0, l128, 5u32, l125)?;
    ops::i32_store(vm, 0, l128, 8u32, l127)?;
    l129 = l128;
    return Ok(l129);
    }

    #[inline(never)]
    pub fn f_09138a9219b8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l1;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            let __t0 = l2;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    l4 = l0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
    }

    #[inline(never)]
    pub fn f_09138a9219b8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_09138a9219b8_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_162cbe8f7d77(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l6 = 2i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            return Ok(l7);
        } else {
        }
    }
    l8 = 2i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_ae556ff938df_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 2i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = l6;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 1i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_ae556ff938df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ae556ff938df_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_30371212ff89(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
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
    let mut l27: i64 = 0i64;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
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
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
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
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l1, 1i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    l3 = l0;
    l4 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
            l5 = s_i32_0;
            l6 = 0i64;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                        break 'blk_4;
                    }
                    l7 = ops::i64_add(l6, l4);
                    'blk_6: {
                        if ops::i64_lt_u(l7, l1) != 0 {
                            s_i64_0 = l7;
                        } else {
                            s_i64_0 = l1;
                        }
                    }
                    l8 = s_i64_0;
                    l9 = ops::i64_add(l8, l4);
                    'blk_7: {
                        if ops::i64_lt_u(l9, l1) != 0 {
                            s_i64_0 = l9;
                        } else {
                            s_i64_0 = l1;
                        }
                    }
                    l10 = s_i64_0;
                    l11 = l6;
                    l12 = l8;
                    'blk_8: {
                        'blk_9: loop {
                            vm.deduct_1(host)?;
                            'blk_10: {
                                if ops::i64_lt_u(l11, l8) != 0 {
                                    s_i32_0 = ops::i64_lt_u(l12, l10);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_8;
                            }
                            l13 = l3;
                            l14 = l11;
                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                            'blk_11: {
                                if ops::i64_lt_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l15 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
                                    l16 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l17 = s_i32_0;
                                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                                    s_i32_0 = l17;
                                } else {
                                    l18 = 0i32;
                                    l19 = 0i64;
                                    l20 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                    l22 = l21;
                                    l23 = 0i64;
                                    l24 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                                    l26 = l25;
                                    l27 = 0i64;
                                    l28 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    l31 = 0i64;
                                    l32 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l33 = s_i32_0;
                                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                                    l34 = l33;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store(vm, 0, l35, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l35, 4u32, l26)?;
                                    ops::i32_store(vm, 0, l35, 8u32, l30)?;
                                    ops::i32_store(vm, 0, l35, 12u32, l34)?;
                                    l36 = l35;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store8(vm, 0, l37, 0u32, l18)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                    s_i32_0 = l37;
                                }
                            }
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                                    l39 = s_i32_0;
                                    l40 = l3;
                                    l41 = l12;
                                    s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                                    'blk_13: {
                                        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l42 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l40, l41, host)?;
                                            l43 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l44 = s_i32_0;
                                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                            s_i32_0 = l44;
                                        } else {
                                            l45 = 0i32;
                                            l46 = 0i64;
                                            l47 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l48 = s_i32_0;
                                            ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                            ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                            l49 = l48;
                                            l50 = 0i64;
                                            l51 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l52 = s_i32_0;
                                            ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                            ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                            l53 = l52;
                                            l54 = 0i64;
                                            l55 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l56 = s_i32_0;
                                            ops::i64_store(vm, 0, l56, 0u32, l54)?;
                                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                                            l57 = l56;
                                            l58 = 0i64;
                                            l59 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l60 = s_i32_0;
                                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                            l61 = l60;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l62 = s_i32_0;
                                            ops::i32_store(vm, 0, l62, 0u32, l49)?;
                                            ops::i32_store(vm, 0, l62, 4u32, l53)?;
                                            ops::i32_store(vm, 0, l62, 8u32, l57)?;
                                            ops::i32_store(vm, 0, l62, 12u32, l61)?;
                                            l63 = l62;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l64 = s_i32_0;
                                            ops::i32_store8(vm, 0, l64, 0u32, l45)?;
                                            ops::i32_store(vm, 0, l64, 4u32, l63)?;
                                            s_i32_0 = l64;
                                        }
                                    }
                                    l65 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
                                            l66 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l39, l66, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l39, host)?;
                                                    l11 = ops::i64_add(l11, 1i64);
                                                } else {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l66, host)?;
                                                    l12 = ops::i64_add(l12, 1i64);
                                                }
                                            }
                                        } else {
                                            l12 = l10;
                                        }
                                    }
                                } else {
                                    l11 = l8;
                                }
                            }
                            continue 'blk_9;
                            break 'blk_9;
                        }
                    }
                    'blk_16: {
                        'blk_17: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l11, l8)) != 0 {
                                break 'blk_16;
                            }
                            l67 = l3;
                            l68 = l11;
                            s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
                            'blk_18: {
                                if ops::i64_lt_u(l68, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l69 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l67, l68, host)?;
                                    l70 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store8(vm, 0, l71, 0u32, l69)?;
                                    ops::i32_store(vm, 0, l71, 4u32, l70)?;
                                    s_i32_0 = l71;
                                } else {
                                    l72 = 0i32;
                                    l73 = 0i64;
                                    l74 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l75 = s_i32_0;
                                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                                    l76 = l75;
                                    l77 = 0i64;
                                    l78 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                    l80 = l79;
                                    l81 = 0i64;
                                    l82 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                                    l84 = l83;
                                    l85 = 0i64;
                                    l86 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                                    l88 = l87;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, l76)?;
                                    ops::i32_store(vm, 0, l89, 4u32, l80)?;
                                    ops::i32_store(vm, 0, l89, 8u32, l84)?;
                                    ops::i32_store(vm, 0, l89, 12u32, l88)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store8(vm, 0, l91, 0u32, l72)?;
                                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                                    s_i32_0 = l91;
                                }
                            }
                            l92 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                                    l93 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l93, host)?;
                                } else {
                                }
                            }
                            l11 = ops::i64_add(l11, 1i64);
                            continue 'blk_17;
                            break 'blk_17;
                        }
                    }
                    'blk_20: {
                        'blk_21: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l12, l10)) != 0 {
                                break 'blk_20;
                            }
                            l94 = l3;
                            l95 = l12;
                            s_i32_1 = ops::i32_load(vm, 0, l94, 4u32)?;
                            'blk_22: {
                                if ops::i64_lt_u(l95, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l96 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l94, l95, host)?;
                                    l97 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l98 = s_i32_0;
                                    ops::i32_store8(vm, 0, l98, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l98, 4u32, l97)?;
                                    s_i32_0 = l98;
                                } else {
                                    l99 = 0i32;
                                    l100 = 0i64;
                                    l101 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i64_store(vm, 0, l102, 0u32, l100)?;
                                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                                    l103 = l102;
                                    l104 = 0i64;
                                    l105 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                                    l107 = l106;
                                    l108 = 0i64;
                                    l109 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l110 = s_i32_0;
                                    ops::i64_store(vm, 0, l110, 0u32, l108)?;
                                    ops::i64_store(vm, 0, l110, 8u32, l109)?;
                                    l111 = l110;
                                    l112 = 0i64;
                                    l113 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l114 = s_i32_0;
                                    ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                    ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                    l115 = l114;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l116 = s_i32_0;
                                    ops::i32_store(vm, 0, l116, 0u32, l103)?;
                                    ops::i32_store(vm, 0, l116, 4u32, l107)?;
                                    ops::i32_store(vm, 0, l116, 8u32, l111)?;
                                    ops::i32_store(vm, 0, l116, 12u32, l115)?;
                                    l117 = l116;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i32_store8(vm, 0, l118, 0u32, l99)?;
                                    ops::i32_store(vm, 0, l118, 4u32, l117)?;
                                    s_i32_0 = l118;
                                }
                            }
                            l119 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l119, 0u32)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l119, 4u32)?;
                                    l120 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l120, host)?;
                                } else {
                                }
                            }
                            l12 = ops::i64_add(l12, 1i64);
                            continue 'blk_21;
                            break 'blk_21;
                        }
                    }
                    l6 = l10;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
            l3 = s_i32_0;
            l4 = ops::i64_mul(l4, 2i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l121 = s_i32_0;
    l122 = 0i32;
    l124 = 0i64;
    l125 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i64_store(vm, 0, l126, 0u32, l124)?;
    ops::i64_store(vm, 0, l126, 8u32, l125)?;
    l127 = l126;
    l128 = 1114112i64;
    l129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i64_store(vm, 0, l130, 0u32, l128)?;
    ops::i64_store(vm, 0, l130, 8u32, l129)?;
    l131 = l130;
    l132 = 1114112i64;
    l133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i64_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    l135 = l134;
    l136 = 1114112i64;
    l137 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i64_store(vm, 0, l138, 0u32, l136)?;
    ops::i64_store(vm, 0, l138, 8u32, l137)?;
    l139 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l140 = s_i32_0;
    ops::i32_store(vm, 0, l140, 0u32, l127)?;
    ops::i32_store(vm, 0, l140, 4u32, l131)?;
    ops::i32_store(vm, 0, l140, 8u32, l135)?;
    ops::i32_store(vm, 0, l140, 12u32, l139)?;
    l123 = l140;
    l141 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l141, 0u32)?;
    l142 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
    l143 = s_i32_0;
    l144 = 0i32;
    'blk_24: {
        'blk_25: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l144, l143) != 0 {
                break 'blk_24;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l142, ops::i32_mul(l144, 4i32)), 0u32)?;
            l145 = s_i32_0;
            'blk_26: {
                'blk_27: {
                    if ops::i32_eqz(l122) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l123, l145, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                    }
                }
                'blk_28: {
                    if s_i32_0 != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l121, l145, host)?;
                        l123 = l145;
                        l122 = 1i32;
                    } else {
                    }
                }
            }
            l144 = ops::i32_add(l144, 1i32);
            continue 'blk_25;
            break 'blk_25;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l121, host)?;
    l146 = s_i32_0;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_98eb49bba77e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l7 = l0;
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
    l8 = l1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_350ffde1bbe4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 5u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = l3;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = l4;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l13 = l4;
            l14 = 1i32;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l13)?;
            ops::i32_store8(vm, 0, l18, 4u32, l14)?;
            ops::i32_store8(vm, 0, l18, 5u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l20 = s_i32_0;
    l21 = l4;
    l22 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l2, host)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, l21)?;
    ops::i32_store8(vm, 0, l26, 4u32, l22)?;
    ops::i32_store8(vm, 0, l26, 5u32, l23)?;
    ops::i32_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_1a36da527196(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l4;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l7 = l8;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
            l13 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
                l14 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                l15 = s_i32_1;
                l16 = l14;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                l17 = s_i32_1;
                ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                ops::i32_store(vm, 0, l17, 4u32, 2i32)?;
                ops::i32_store(vm, 0, l17, 8u32, 2i32)?;
                ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l17, 16u32, l15)?;
                ops::i32_store(vm, 0, l17, 20u32, l16)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l17, host)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l19 = l5;
                        l20 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l21 = s_i32_0;
                        ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                        ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                        l22 = l21;
                        s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l24 = s_i32_0;
                        ops::i32_store(vm, 0, l24, 0u32, l19)?;
                        ops::i32_store8(vm, 0, l24, 4u32, l20)?;
                        ops::i32_store(vm, 0, l24, 8u32, l22)?;
                        ops::i32_store(vm, 0, l24, 12u32, l23)?;
                        l25 = l24;
                        return Ok(l25);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                l28 = s_i32_0;
                l29 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l29, l28) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                        l30 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l31 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l14, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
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
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, host)?;
                                    l32 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                    'blk_13: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l33 = l5;
                                            l34 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l35 = s_i32_0;
                                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                            l36 = l35;
                                            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                            l37 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l38 = s_i32_0;
                                            ops::i32_store(vm, 0, l38, 0u32, l33)?;
                                            ops::i32_store8(vm, 0, l38, 4u32, l34)?;
                                            ops::i32_store(vm, 0, l38, 8u32, l36)?;
                                            ops::i32_store(vm, 0, l38, 12u32, l37)?;
                                            l39 = l38;
                                            return Ok(l39);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 5u32)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                            l40 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l40, host)?;
                                            l41 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                            l5 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    l42 = l5;
                                                    l43 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l44 = s_i32_0;
                                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                                    l45 = l44;
                                                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                    l46 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l47 = s_i32_0;
                                                    ops::i32_store(vm, 0, l47, 0u32, l42)?;
                                                    ops::i32_store8(vm, 0, l47, 4u32, l43)?;
                                                    ops::i32_store(vm, 0, l47, 8u32, l45)?;
                                                    ops::i32_store(vm, 0, l47, 12u32, l46)?;
                                                    l48 = l47;
                                                    return Ok(l48);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                                    l49 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l2, host)?;
                                                                    'blk_19: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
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
                                                    'blk_20: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                                            l50 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l5, l50, l1, host)?;
                                                            l51 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                                                            l5 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                                                            'blk_21: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l52 = l5;
                                                                    l53 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l54 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                                                    l55 = l54;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                                                                    l56 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l57 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l57, 0u32, l52)?;
                                                                    ops::i32_store8(vm, 0, l57, 4u32, l53)?;
                                                                    ops::i32_store(vm, 0, l57, 8u32, l55)?;
                                                                    ops::i32_store(vm, 0, l57, 12u32, l56)?;
                                                                    l58 = l57;
                                                                    return Ok(l58);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 5u32)?;
                                                            'blk_22: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l7, l50, host)?;
                                                                    l7 = s_i32_0;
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
                        }
                        l29 = ops::i32_add(l29, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l59 = l5;
    l60 = 1i32;
    l61 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l59)?;
    ops::i32_store8(vm, 0, l64, 4u32, l60)?;
    ops::i32_store(vm, 0, l64, 8u32, l61)?;
    ops::i32_store(vm, 0, l64, 12u32, l63)?;
    l65 = l64;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_b3af7590557f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l3 = l4;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_1;
    l6 = l1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l5)?;
    ops::i32_store(vm, 0, l7, 20u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l2;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, s_i32_1, host)?;
                        l22 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                        'blk_7: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l23 = l2;
                                l24 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l25 = s_i32_0;
                                ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                                ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                                l26 = l25;
                                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                                l27 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l28 = s_i32_0;
                                ops::i32_store(vm, 0, l28, 0u32, l23)?;
                                ops::i32_store8(vm, 0, l28, 4u32, l24)?;
                                ops::i32_store(vm, 0, l28, 8u32, l26)?;
                                ops::i32_store(vm, 0, l28, 12u32, l27)?;
                                l29 = l28;
                                return Ok(l29);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l22, 5u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l1, host)?;
                                'blk_9: {
                                    if s_i32_0 != 0 {
                                        s_i32_1 = ops::i32_load(vm, 0, l21, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, s_i32_1, host)?;
                                        l3 = s_i32_0;
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l1, host)?;
                                'blk_10: {
                                    if s_i32_0 != 0 {
                                        s_i32_1 = ops::i32_load(vm, 0, l21, 8u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, s_i32_1, host)?;
                                        l3 = s_i32_0;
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
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l30 = l2;
    l31 = 1i32;
    l32 = l3;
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
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_eb264d8bac84(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l3 = l5;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), 32i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l3, l6, l1, host)?;
            l7 = s_i32_0;
            l6 = ops::i64_add(l6, 1i64);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l14, host)?;
                        l3 = s_i32_0;
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l15 = l2;
    l16 = 1i32;
    l17 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l15)?;
    ops::i32_store8(vm, 0, l20, 4u32, l16)?;
    ops::i32_store(vm, 0, l20, 8u32, l17)?;
    ops::i32_store(vm, 0, l20, 12u32, l19)?;
    l21 = l20;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_25302ff6173f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l7 = l0;
                        l8 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                        ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                        l11 = l10;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l12 = s_i32_0;
                        ops::i32_store(vm, 0, l12, 0u32, l7)?;
                        ops::i32_store8(vm, 0, l12, 4u32, l8)?;
                        ops::i32_store(vm, 0, l12, 8u32, l9)?;
                        ops::i32_store(vm, 0, l12, 12u32, l11)?;
                        l13 = l12;
                        return Ok(l13);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l17 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l14, 8u32)?;
    l18 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l19 = s_i32_1;
    ops::i32_store(vm, 0, l19, 0u32, l17)?;
    ops::i32_store(vm, 0, l19, 4u32, l18)?;
    l20 = l19;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 16u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l23 = s_i32_0;
    vm.memory_copy(0, 0, l23, l16, 36i32, host)?;
    ops::i32_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    l25 = l24;
    l26 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l25)?;
    ops::i32_store8(vm, 0, l30, 4u32, l26)?;
    ops::i32_store(vm, 0, l30, 8u32, l27)?;
    ops::i32_store(vm, 0, l30, 12u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_14deecd9a00b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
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
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l17 = s_i32_0;
    l18 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l1, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, l17)?;
    ops::i32_store8(vm, 0, l22, 4u32, l18)?;
    ops::i32_store8(vm, 0, l22, 5u32, l19)?;
    ops::i32_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_b10f73626abd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            return Ok(l8);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            return Ok(l9);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            return Ok(l10);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            return Ok(l11);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            return Ok(l13);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_a756efc76489(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l1)?;
            ops::i32_store8(vm, 0, l6, 4u32, l2)?;
            ops::i32_store(vm, 0, l6, 8u32, l3)?;
            ops::i32_store(vm, 0, l6, 12u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 38i32, host)?;
    l8 = s_i32_3;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 22i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 22i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l8, 16u32, 7598819836007109422i64)?;
    ops::i64_store(vm, 0, l8, 24u32, 7598805589465119331i64)?;
    ops::i32_store8(vm, 0, l8, 32u32, 111i32)?;
    ops::i32_store8(vm, 0, l8, 33u32, 110i32)?;
    ops::i32_store8(vm, 0, l8, 34u32, 115i32)?;
    ops::i32_store8(vm, 0, l8, 35u32, 104i32)?;
    ops::i32_store8(vm, 0, l8, 36u32, 105i32)?;
    ops::i32_store8(vm, 0, l8, 37u32, 112i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, s_i32_2, s_i32_3, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l11 = s_i32_0;
    l12 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l13 = s_i32_0;
    vm.memory_copy(0, 0, l13, l11, 36i32, host)?;
    ops::i32_store8(vm, 0, l13, 12u32, l12)?;
    l14 = l13;
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l16 = s_i32_0;
    vm.memory_copy(0, 0, l16, l14, 36i32, host)?;
    ops::i32_store(vm, 0, l16, 16u32, l15)?;
    l17 = l16;
    l18 = l17;
    l19 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, l18)?;
    ops::i32_store8(vm, 0, l23, 4u32, l19)?;
    ops::i32_store(vm, 0, l23, 8u32, l20)?;
    ops::i32_store(vm, 0, l23, 12u32, l22)?;
    l24 = l23;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_cf98ae9f2c4f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l3;
            l5 = 0i32;
            l6 = 0i32;
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l4)?;
            ops::i32_store8(vm, 0, l15, 4u32, l5)?;
            ops::i32_store8(vm, 0, l15, 5u32, l6)?;
            ops::i32_store(vm, 0, l15, 8u32, l10)?;
            ops::i32_store(vm, 0, l15, 12u32, l12)?;
            ops::i32_store8(vm, 0, l15, 16u32, l13)?;
            ops::i32_store(vm, 0, l15, 20u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l18 = l3;
            l19 = 1i32;
            l20 = 0i32;
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l18)?;
            ops::i32_store8(vm, 0, l30, 4u32, l19)?;
            ops::i32_store8(vm, 0, l30, 5u32, l20)?;
            ops::i32_store(vm, 0, l30, 8u32, l24)?;
            ops::i32_store(vm, 0, l30, 12u32, l26)?;
            ops::i32_store8(vm, 0, l30, 16u32, l27)?;
            ops::i32_store(vm, 0, l30, 20u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l1, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l33 = l3;
            l34 = 0i32;
            l35 = 0i32;
            l36 = 1114112i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            l42 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l33)?;
            ops::i32_store8(vm, 0, l44, 4u32, l34)?;
            ops::i32_store8(vm, 0, l44, 5u32, l35)?;
            ops::i32_store(vm, 0, l44, 8u32, l39)?;
            ops::i32_store(vm, 0, l44, 12u32, l41)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l44, 16u32, l42)?;
            ops::i32_store(vm, 0, l44, 20u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
    l46 = s_i32_0;
    l47 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l48 = s_i32_0;
    l49 = l46;
    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
    l51 = s_i32_0;
    l52 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l52, l51) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l50, ops::i32_mul(l52, 4i32)), 0u32)?;
            l53 = s_i32_0;
            'blk_6: {
                l54 = l17;
                s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                l55 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                l56 = s_i32_0;
                l57 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l57, l56) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l55, ops::i32_mul(l57, 4i32)), 0u32)?;
                        l58 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l58, host)?;
                            l59 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            l60 = s_i32_1;
                            l61 = l53;
                            l62 = l59;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l63 = s_i32_1;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l63, 16u32, l60)?;
                            ops::i32_store(vm, 0, l63, 20u32, l61)?;
                            ops::i32_store(vm, 0, l63, 24u32, l62)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l63, host)?;
                            l64 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l65 = l3;
                                    l66 = 0i32;
                                    l67 = 0i32;
                                    l68 = 1114112i64;
                                    l69 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                    l71 = l70;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                                    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                                    l73 = l72;
                                    l74 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                                    l75 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, l65)?;
                                    ops::i32_store8(vm, 0, l76, 4u32, l66)?;
                                    ops::i32_store8(vm, 0, l76, 5u32, l67)?;
                                    ops::i32_store(vm, 0, l76, 8u32, l71)?;
                                    ops::i32_store(vm, 0, l76, 12u32, l73)?;
                                    ops::i32_store8(vm, 0, l76, 16u32, l74)?;
                                    ops::i32_store(vm, 0, l76, 20u32, l75)?;
                                    l77 = l76;
                                    return Ok(l77);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                            l78 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                            l80 = s_i32_0;
                            l81 = 0i32;
                            'blk_11: {
                                'blk_12: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l81, l80) != 0 {
                                        break 'blk_11;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l79, ops::i32_mul(l81, 4i32)), 0u32)?;
                                    l82 = s_i32_0;
                                    'blk_13: {
                                        s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                        l83 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                                        'blk_14: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                                                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                                                'blk_15: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l53, host)?;
                                                        'blk_16: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l83, 12u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l59, host)?;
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
                                        'blk_17: {
                                            if s_i32_0 != 0 {
                                                s_i32_1 = ops::i32_load(vm, 0, l82, 0u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l3, s_i32_1, host)?;
                                                l84 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                                                l3 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                                                'blk_18: {
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        l85 = l3;
                                                        l86 = 0i32;
                                                        l87 = 0i32;
                                                        l88 = 1114112i64;
                                                        l89 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l90 = s_i32_0;
                                                        ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                                        ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                                        l91 = l90;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l92 = s_i32_0;
                                                        ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                                        ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                                        l93 = l92;
                                                        l94 = 1i32;
                                                        s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                                                        l95 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                                        l96 = s_i32_0;
                                                        ops::i32_store(vm, 0, l96, 0u32, l85)?;
                                                        ops::i32_store8(vm, 0, l96, 4u32, l86)?;
                                                        ops::i32_store8(vm, 0, l96, 5u32, l87)?;
                                                        ops::i32_store(vm, 0, l96, 8u32, l91)?;
                                                        ops::i32_store(vm, 0, l96, 12u32, l93)?;
                                                        ops::i32_store8(vm, 0, l96, 16u32, l94)?;
                                                        ops::i32_store(vm, 0, l96, 20u32, l95)?;
                                                        l97 = l96;
                                                        return Ok(l97);
                                                    } else {
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l84, 5u32)?;
                                                'blk_19: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l53, host)?;
                                                        l98 = s_i32_0;
                                                        'blk_20: {
                                                            if ops::i32_eqz(l47) != 0 {
                                                                s_i32_0 = 1i32;
                                                            } else {
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l98, l48, host)?;
                                                            }
                                                        }
                                                        'blk_21: {
                                                            if s_i32_0 != 0 {
                                                                l48 = l98;
                                                                l47 = 1i32;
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
                                    l81 = ops::i32_add(l81, 1i32);
                                    continue 'blk_12;
                                    break 'blk_12;
                                }
                            }
                        }
                        l57 = ops::i32_add(l57, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l52 = ops::i32_add(l52, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_22: {
        if l47 != 0 {
            l99 = l3;
            l100 = 1i32;
            l101 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l48, host)?;
            l102 = s_i32_0;
            l103 = l46;
            l104 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            l106 = l105;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l99)?;
            ops::i32_store8(vm, 0, l107, 4u32, l100)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l107, 5u32, l101)?;
            ops::i32_store(vm, 0, l107, 8u32, l102)?;
            ops::i32_store(vm, 0, l107, 12u32, l103)?;
            ops::i32_store8(vm, 0, l107, 16u32, l104)?;
            ops::i32_store(vm, 0, l107, 20u32, l106)?;
            l108 = l107;
            return Ok(l108);
        } else {
        }
    }
    l109 = l3;
    l110 = 1i32;
    l111 = 0i32;
    l112 = 1114112i64;
    l113 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l114 = s_i32_0;
    ops::i64_store(vm, 0, l114, 0u32, l112)?;
    ops::i64_store(vm, 0, l114, 8u32, l113)?;
    l115 = l114;
    l116 = l46;
    l117 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    l119 = l118;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, l109)?;
    ops::i32_store8(vm, 0, l120, 4u32, l110)?;
    ops::i32_store8(vm, 0, l120, 5u32, l111)?;
    ops::i32_store(vm, 0, l120, 8u32, l115)?;
    ops::i32_store(vm, 0, l120, 12u32, l116)?;
    ops::i32_store8(vm, 0, l120, 16u32, l117)?;
    ops::i32_store(vm, 0, l120, 20u32, l119)?;
    l121 = l120;
    return Ok(l121);
    }

    #[inline(never)]
    pub fn f_91c3d8fd4751(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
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
    let mut l117: i64 = 0i64;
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
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    l5 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l4;
            l7 = l5;
            l8 = 0i32;
            l9 = 0i32;
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l6)?;
            ops::i32_store(vm, 0, l17, 4u32, l7)?;
            ops::i32_store8(vm, 0, l17, 8u32, l8)?;
            ops::i32_store8(vm, 0, l17, 9u32, l9)?;
            ops::i32_store(vm, 0, l17, 12u32, l13)?;
            ops::i32_store(vm, 0, l17, 16u32, l15)?;
            ops::i32_store(vm, 0, l17, 20u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l19 = l4;
            l20 = l5;
            l21 = 1i32;
            l22 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l19)?;
            ops::i32_store(vm, 0, l27, 4u32, l20)?;
            ops::i32_store8(vm, 0, l27, 8u32, l21)?;
            ops::i32_store8(vm, 0, l27, 9u32, l22)?;
            ops::i32_store(vm, 0, l27, 12u32, l23)?;
            ops::i32_store(vm, 0, l27, 16u32, l24)?;
            ops::i32_store(vm, 0, l27, 20u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 16u32)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l31 = l4;
            l32 = l5;
            l33 = 0i32;
            l34 = 0i32;
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l31)?;
            ops::i32_store(vm, 0, l42, 4u32, l32)?;
            ops::i32_store8(vm, 0, l42, 8u32, l33)?;
            ops::i32_store8(vm, 0, l42, 9u32, l34)?;
            ops::i32_store(vm, 0, l42, 12u32, l38)?;
            ops::i32_store(vm, 0, l42, 16u32, l40)?;
            ops::i32_store(vm, 0, l42, 20u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l45 = l4;
            l46 = l5;
            l47 = 0i32;
            l48 = 0i32;
            vm.deduct_1(host)?;
            l49 = 1114112i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l45)?;
            ops::i32_store(vm, 0, l56, 4u32, l46)?;
            ops::i32_store8(vm, 0, l56, 8u32, l47)?;
            ops::i32_store8(vm, 0, l56, 9u32, l48)?;
            ops::i32_store(vm, 0, l56, 12u32, l52)?;
            ops::i32_store(vm, 0, l56, 16u32, l54)?;
            ops::i32_store(vm, 0, l56, 20u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
    l58 = s_i32_0;
    l59 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l58, 4u32)?;
    vm.deduct_1(host)?;
    'blk_5: {
        if ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l60 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l58, l59, host)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l62 = s_i32_0;
            ops::i32_store8(vm, 0, l62, 0u32, l60)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            s_i32_0 = l62;
        } else {
            l63 = 0i32;
            l64 = 0i64;
            l65 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i64_store(vm, 0, l66, 0u32, l64)?;
            ops::i64_store(vm, 0, l66, 8u32, l65)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l68 = s_i32_0;
            ops::i32_store8(vm, 0, l68, 0u32, l63)?;
            ops::i32_store(vm, 0, l68, 4u32, l67)?;
            s_i32_0 = l68;
        }
    }
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
            l70 = s_i32_0;
            s_i32_0 = l70;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        }
    }
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
    l72 = s_i32_0;
    l73 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l72, 4u32)?;
    'blk_7: {
        if ops::i64_lt_u(l73, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l74 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l72, l73, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l74)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            s_i32_0 = l76;
        } else {
            l77 = 0i32;
            l78 = 0i64;
            l79 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l77)?;
            ops::i32_store(vm, 0, l82, 4u32, l81)?;
            s_i32_0 = l82;
        }
    }
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
            l84 = s_i32_0;
            s_i32_0 = l84;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        }
    }
    l85 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l71, s_i32_1, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l71, s_i32_1, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l85, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, host)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l2, host)?;
                    l87 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l87, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, s_i32_1, host)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l87, 4u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l88 = l4;
                            l89 = l5;
                            l90 = 0i32;
                            l91 = 0i32;
                            l92 = 1114112i64;
                            l93 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l94 = s_i32_0;
                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                            l95 = l94;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                            l97 = l96;
                            s_i32_0 = ops::i32_load(vm, 0, l87, 20u32)?;
                            l98 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l99 = s_i32_0;
                            ops::i32_store(vm, 0, l99, 0u32, l88)?;
                            ops::i32_store(vm, 0, l99, 4u32, l89)?;
                            ops::i32_store8(vm, 0, l99, 8u32, l90)?;
                            ops::i32_store8(vm, 0, l99, 9u32, l91)?;
                            ops::i32_store(vm, 0, l99, 12u32, l95)?;
                            ops::i32_store(vm, 0, l99, 16u32, l97)?;
                            ops::i32_store(vm, 0, l99, 20u32, l98)?;
                            l100 = l99;
                            return Ok(l100);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l87, 5u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l101 = l4;
                            l102 = l5;
                            l103 = 1i32;
                            l104 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
                            l105 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l87, 12u32)?;
                            l106 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                            l108 = l107;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store(vm, 0, l109, 0u32, l101)?;
                            ops::i32_store(vm, 0, l109, 4u32, l102)?;
                            ops::i32_store8(vm, 0, l109, 8u32, l103)?;
                            ops::i32_store8(vm, 0, l109, 9u32, l104)?;
                            ops::i32_store(vm, 0, l109, 12u32, l105)?;
                            ops::i32_store(vm, 0, l109, 16u32, l106)?;
                            ops::i32_store(vm, 0, l109, 20u32, l108)?;
                            l110 = l109;
                            return Ok(l110);
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_15: {
        if ops::i32_eqz(l29) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l111, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l112 = l4;
                    l113 = l5;
                    l114 = 0i32;
                    l115 = 0i32;
                    l116 = 1114112i64;
                    l117 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i64_store(vm, 0, l118, 0u32, l116)?;
                    ops::i64_store(vm, 0, l118, 8u32, l117)?;
                    l119 = l118;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                    l121 = l120;
                    s_i32_0 = ops::i32_load(vm, 0, l111, 12u32)?;
                    l122 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l123 = s_i32_0;
                    ops::i32_store(vm, 0, l123, 0u32, l112)?;
                    ops::i32_store(vm, 0, l123, 4u32, l113)?;
                    ops::i32_store8(vm, 0, l123, 8u32, l114)?;
                    ops::i32_store8(vm, 0, l123, 9u32, l115)?;
                    ops::i32_store(vm, 0, l123, 12u32, l119)?;
                    ops::i32_store(vm, 0, l123, 16u32, l121)?;
                    ops::i32_store(vm, 0, l123, 20u32, l122)?;
                    l124 = l123;
                    return Ok(l124);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l111, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_17: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l125 = l4;
                    l126 = l5;
                    l127 = 1i32;
                    l128 = 1i32;
                    l129 = l2;
                    l130 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                    ops::i32_store(vm, 0, l131, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l131, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l131, 16u32, l130)?;
                    l132 = l131;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                    l134 = l133;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, l125)?;
                    ops::i32_store(vm, 0, l135, 4u32, l126)?;
                    ops::i32_store8(vm, 0, l135, 8u32, l127)?;
                    ops::i32_store8(vm, 0, l135, 9u32, l128)?;
                    ops::i32_store(vm, 0, l135, 12u32, l129)?;
                    ops::i32_store(vm, 0, l135, 16u32, l132)?;
                    ops::i32_store(vm, 0, l135, 20u32, l134)?;
                    l136 = l135;
                    return Ok(l136);
                } else {
                }
            }
        } else {
        }
    }
    l137 = l4;
    l138 = l5;
    l139 = 1i32;
    l140 = 0i32;
    l141 = 1114112i64;
    l142 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l143 = s_i32_0;
    ops::i64_store(vm, 0, l143, 0u32, l141)?;
    ops::i64_store(vm, 0, l143, 8u32, l142)?;
    l144 = l143;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
    l146 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
    l148 = l147;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l149 = s_i32_0;
    ops::i32_store(vm, 0, l149, 0u32, l137)?;
    ops::i32_store(vm, 0, l149, 4u32, l138)?;
    ops::i32_store8(vm, 0, l149, 8u32, l139)?;
    ops::i32_store8(vm, 0, l149, 9u32, l140)?;
    ops::i32_store(vm, 0, l149, 12u32, l144)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l149, 16u32, l146)?;
    ops::i32_store(vm, 0, l149, 20u32, l148)?;
    l150 = l149;
    return Ok(l150);
    }

    #[inline(never)]
    pub fn f_8e12e2ecc520(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_1;
    l4 = l1;
    l5 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l3)?;
    ops::i32_store(vm, 0, l6, 20u32, l4)?;
    ops::i32_store(vm, 0, l6, 24u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l9)?;
            ops::i32_store8(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    l14 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    l15 = l16;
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
                s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l1, host)?;
                                'blk_7: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l2, host)?;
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
                'blk_8: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, s_i32_1, host)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                        l8 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                        'blk_9: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l24 = l8;
                                l25 = 2i32;
                                s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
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
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                l29 = s_i32_0;
                                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                l30 = s_i32_1;
                                l31 = l29;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                l32 = s_i32_1;
                                ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                ops::i32_store(vm, 0, l32, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l32, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l32, 16u32, l30)?;
                                ops::i32_store(vm, 0, l32, 20u32, l31)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, l32, host)?;
                                l33 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                                l8 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                'blk_11: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l34 = l8;
                                        l35 = 2i32;
                                        s_i32_0 = ops::i32_load(vm, 0, l33, 12u32)?;
                                        l36 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                        l37 = s_i32_0;
                                        ops::i32_store(vm, 0, l37, 0u32, l34)?;
                                        ops::i32_store8(vm, 0, l37, 4u32, l35)?;
                                        ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                        l38 = l37;
                                        return Ok(l38);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                l39 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                                l40 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                                l41 = s_i32_0;
                                l42 = 0i32;
                                'blk_12: {
                                    'blk_13: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l42, l41) != 0 {
                                            break 'blk_12;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                                        l43 = s_i32_0;
                                        'blk_14: {
                                            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            l44 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l29, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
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
                                            'blk_18: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, s_i32_1, host)?;
                                                    l45 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                    l8 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    'blk_19: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l46 = l8;
                                                            l47 = 2i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            l48 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l49 = s_i32_0;
                                                            ops::i32_store(vm, 0, l49, 0u32, l46)?;
                                                            ops::i32_store8(vm, 0, l49, 4u32, l47)?;
                                                            ops::i32_store(vm, 0, l49, 8u32, l48)?;
                                                            l50 = l49;
                                                            return Ok(l50);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 5u32)?;
                                                    'blk_20: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l44, 12u32)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l8, s_i32_1, host)?;
                                                            l51 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                                                            l8 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
                                                            'blk_21: {
                                                                if s_i32_0 != 0 {
                                                                    l52 = l51;
                                                                    return Ok(l52);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
                                                            'blk_22: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                                                                    l15 = s_i32_0;
                                                                    l14 = 1i32;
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
                                        continue 'blk_13;
                                        break 'blk_13;
                                    }
                                }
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
    'blk_23: {
        if l14 != 0 {
            l53 = l8;
            l54 = 1i32;
            l55 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l53)?;
            ops::i32_store8(vm, 0, l56, 4u32, l54)?;
            ops::i32_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    l58 = l8;
    l59 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    l61 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, l58)?;
    ops::i32_store8(vm, 0, l62, 4u32, l59)?;
    ops::i32_store(vm, 0, l62, 8u32, l61)?;
    l63 = l62;
    return Ok(l63);
    }

    #[inline(never)]
    pub fn f_d25f14067f51(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l2;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l8, host)?;
                l9 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                l10 = s_i32_1;
                l11 = l1;
                l12 = l9;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                l13 = s_i32_1;
                ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
                ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
                ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l13, 16u32, l10)?;
                ops::i32_store(vm, 0, l13, 20u32, l11)?;
                ops::i32_store(vm, 0, l13, 24u32, l12)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l13, host)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l15 = l3;
                        l16 = 0i32;
                        l17 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store(vm, 0, l19, 0u32, l15)?;
                        ops::i32_store8(vm, 0, l19, 4u32, l16)?;
                        ops::i32_store8(vm, 0, l19, 5u32, l17)?;
                        ops::i32_store(vm, 0, l19, 8u32, l18)?;
                        l20 = l19;
                        return Ok(l20);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                l23 = s_i32_0;
                l24 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l24, l23) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
                        l25 = s_i32_0;
                        'blk_7: {
                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l26 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
                                            'blk_10: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l9, host)?;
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
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, s_i32_1, host)?;
                                    l27 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                                    l3 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
                                    'blk_12: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l28 = l27;
                                            return Ok(l28);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 5u32)?;
                                    'blk_13: {
                                        if s_i32_0 != 0 {
                                            l29 = l3;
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
                        }
                        l24 = ops::i32_add(l24, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l36 = l3;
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
    pub fn f_e3d749f88b86(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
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
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eqz(l4) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if l2 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l9 = l0;
            l10 = l1;
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l9)?;
            ops::i32_store(vm, 0, l16, 4u32, l10)?;
            ops::i32_store8(vm, 0, l16, 8u32, l11)?;
            ops::i32_store(vm, 0, l16, 12u32, l13)?;
            ops::i32_store(vm, 0, l16, 16u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    l18 = l0;
    l19 = l1;
    l20 = l8;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_5;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_7: {
                s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                'blk_8: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l24, 12u32)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                        s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l18, s_i32_1, s_i32_2, host)?;
                        l25 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l26 = l18;
                                l27 = l19;
                                l28 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l29 = s_i32_0;
                                ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                l30 = l29;
                                s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                l31 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l32 = s_i32_0;
                                ops::i32_store(vm, 0, l32, 0u32, l26)?;
                                ops::i32_store(vm, 0, l32, 4u32, l27)?;
                                ops::i32_store8(vm, 0, l32, 8u32, l28)?;
                                ops::i32_store(vm, 0, l32, 12u32, l30)?;
                                ops::i32_store(vm, 0, l32, 16u32, l31)?;
                                l33 = l32;
                                return Ok(l33);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
                        'blk_11: {
                            if s_i32_0 != 0 {
                                l34 = l18;
                                l35 = l19;
                                l36 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l37 = s_i32_0;
                                ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                                ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                                l38 = l37;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l39 = s_i32_0;
                                ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                l40 = l39;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store(vm, 0, l41, 0u32, l34)?;
                                ops::i32_store(vm, 0, l41, 4u32, l35)?;
                                ops::i32_store8(vm, 0, l41, 8u32, l36)?;
                                ops::i32_store(vm, 0, l41, 12u32, l38)?;
                                ops::i32_store(vm, 0, l41, 16u32, l40)?;
                                l42 = l41;
                                return Ok(l42);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l43, 16u32, 3271131133926534741i64)?;
    ops::i32_store8(vm, 0, l43, 24u32, 49i32)?;
    ops::i32_store8(vm, 0, l43, 25u32, 55i32)?;
    ops::i32_store8(vm, 0, l43, 26u32, 46i32)?;
    ops::i32_store8(vm, 0, l43, 27u32, 48i32)?;
    ops::i32_store8(vm, 0, l43, 28u32, 46i32)?;
    ops::i32_store8(vm, 0, l43, 29u32, 48i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l43, host)?;
    l44 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l18, s_i32_1, s_i32_2, l44, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l46 = l18;
            l47 = l19;
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = ops::i32_load(vm, 0, l45, 12u32)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l46)?;
            ops::i32_store(vm, 0, l52, 4u32, l47)?;
            ops::i32_store8(vm, 0, l52, 8u32, l48)?;
            ops::i32_store(vm, 0, l52, 12u32, l50)?;
            ops::i32_store(vm, 0, l52, 16u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_13: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l54 = l18;
            l55 = l19;
            l56 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l61 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l61, 0u32, l54)?;
            ops::i32_store(vm, 0, l61, 4u32, l55)?;
            ops::i32_store8(vm, 0, l61, 8u32, l56)?;
            ops::i32_store(vm, 0, l61, 12u32, l58)?;
            ops::i32_store(vm, 0, l61, 16u32, l60)?;
            l62 = l61;
            return Ok(l62);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l19, s_i32_1, s_i32_2, l44, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l64 = l18;
            l65 = l19;
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
            l69 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, l64)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l70, 4u32, l65)?;
            ops::i32_store8(vm, 0, l70, 8u32, l66)?;
            ops::i32_store(vm, 0, l70, 12u32, l68)?;
            ops::i32_store(vm, 0, l70, 16u32, l69)?;
            l71 = l70;
            return Ok(l71);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l72 = l18;
            l73 = l19;
            l74 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l77 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l72)?;
            ops::i32_store(vm, 0, l79, 4u32, l73)?;
            ops::i32_store8(vm, 0, l79, 8u32, l74)?;
            ops::i32_store(vm, 0, l79, 12u32, l76)?;
            ops::i32_store(vm, 0, l79, 16u32, l78)?;
            l80 = l79;
            return Ok(l80);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    l81 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    l82 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l83 = s_i32_1;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l83, 16u32, l81)?;
    ops::i32_store(vm, 0, l83, 20u32, l82)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, l83, host)?;
    l84 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l85 = l18;
            l86 = l19;
            l87 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            l89 = l88;
            s_i32_0 = ops::i32_load(vm, 0, l84, 12u32)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l85)?;
            ops::i32_store(vm, 0, l91, 4u32, l86)?;
            ops::i32_store8(vm, 0, l91, 8u32, l87)?;
            ops::i32_store(vm, 0, l91, 12u32, l89)?;
            ops::i32_store(vm, 0, l91, 16u32, l90)?;
            l92 = l91;
            return Ok(l92);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l93, 0u32)?;
    l94 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
    l95 = s_i32_0;
    l96 = 0i32;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l96, l95) != 0 {
                break 'blk_17;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l94, ops::i32_mul(l96, 4i32)), 0u32)?;
            l97 = s_i32_0;
            'blk_19: {
                s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                l98 = s_i32_0;
                l99 = 0i32;
                s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
                'blk_20: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_21: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l98, 16u32)?;
                        l100 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
                        l101 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                        l102 = s_i32_0;
                        l103 = 0i32;
                        'blk_22: {
                            'blk_23: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l103, l102) != 0 {
                                    break 'blk_22;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l101, ops::i32_mul(l103, 4i32)), 0u32)?;
                                l104 = s_i32_0;
                                'blk_24: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l104, l5, host)?;
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            l99 = 1i32;
                                        } else {
                                        }
                                    }
                                }
                                l103 = ops::i32_add(l103, 1i32);
                                continue 'blk_23;
                                break 'blk_23;
                            }
                        }
                    } else {
                    }
                }
                'blk_26: {
                    if l99 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l97, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l19, s_i32_1, host)?;
                        l105 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                        l19 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                        'blk_27: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l106 = l18;
                                l107 = l19;
                                l108 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l109 = s_i32_0;
                                ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                l110 = l109;
                                s_i32_0 = ops::i32_load(vm, 0, l105, 8u32)?;
                                l111 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l112 = s_i32_0;
                                ops::i32_store(vm, 0, l112, 0u32, l106)?;
                                ops::i32_store(vm, 0, l112, 4u32, l107)?;
                                ops::i32_store8(vm, 0, l112, 8u32, l108)?;
                                ops::i32_store(vm, 0, l112, 12u32, l110)?;
                                ops::i32_store(vm, 0, l112, 16u32, l111)?;
                                l113 = l112;
                                return Ok(l113);
                            } else {
                            }
                        }
                        l114 = 0i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l105, 5u32)?;
                        'blk_28: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l97, 0u32)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                s_i32_2 = ops::i32_load(vm, 0, l63, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l19, s_i32_1, s_i32_2, host)?;
                                l115 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
                                l19 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
                                'blk_29: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l116 = l18;
                                        l117 = l19;
                                        l118 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l119 = s_i32_0;
                                        ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                        ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                        l120 = l119;
                                        s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
                                        l121 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                        l122 = s_i32_0;
                                        ops::i32_store(vm, 0, l122, 0u32, l116)?;
                                        ops::i32_store(vm, 0, l122, 4u32, l117)?;
                                        ops::i32_store8(vm, 0, l122, 8u32, l118)?;
                                        ops::i32_store(vm, 0, l122, 12u32, l120)?;
                                        ops::i32_store(vm, 0, l122, 16u32, l121)?;
                                        l123 = l122;
                                        return Ok(l123);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l115, 5u32)?;
                                l114 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_30: {
                            if l114 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l98, 12u32)?;
                                s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l19, s_i32_1, s_i32_2, host)?;
                                l124 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                                l19 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l124, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                'blk_31: {
                                    if s_i32_0 != 0 {
                                        l125 = l18;
                                        l126 = l19;
                                        l127 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l128 = s_i32_0;
                                        ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                                        ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                                        l129 = l128;
                                        s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                                        l130 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                        l131 = s_i32_0;
                                        ops::i32_store(vm, 0, l131, 0u32, l125)?;
                                        ops::i32_store(vm, 0, l131, 4u32, l126)?;
                                        ops::i32_store8(vm, 0, l131, 8u32, l127)?;
                                        ops::i32_store(vm, 0, l131, 12u32, l129)?;
                                        ops::i32_store(vm, 0, l131, 16u32, l130)?;
                                        l132 = l131;
                                        return Ok(l132);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l124, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 1i32, host)?;
                                'blk_32: {
                                    if s_i32_0 != 0 {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                        s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
                                        s_i32_3 = ops::i32_load(vm, 0, l124, 8u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l18, s_i32_1, s_i32_2, s_i32_3, host)?;
                                        l133 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
                                        l18 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l133, 4u32)?;
                                        'blk_33: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l134 = l18;
                                                l135 = l19;
                                                l136 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                l137 = s_i32_0;
                                                ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                                ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                                l138 = l137;
                                                s_i32_0 = ops::i32_load(vm, 0, l133, 12u32)?;
                                                l139 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                                l140 = s_i32_0;
                                                ops::i32_store(vm, 0, l140, 0u32, l134)?;
                                                ops::i32_store(vm, 0, l140, 4u32, l135)?;
                                                ops::i32_store8(vm, 0, l140, 8u32, l136)?;
                                                ops::i32_store(vm, 0, l140, 12u32, l138)?;
                                                ops::i32_store(vm, 0, l140, 16u32, l139)?;
                                                l141 = l140;
                                                return Ok(l141);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l133, 8u32)?;
                                        l142 = s_i32_0;
                                        l143 = 0i64;
                                        s_i32_1 = ops::i32_load(vm, 0, l142, 4u32)?;
                                        'blk_34: {
                                            if ops::i64_lt_u(l143, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l144 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l142, l143, host)?;
                                                l145 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                l146 = s_i32_0;
                                                ops::i32_store8(vm, 0, l146, 0u32, l144)?;
                                                ops::i32_store(vm, 0, l146, 4u32, l145)?;
                                                s_i32_0 = l146;
                                            } else {
                                                l147 = 0i32;
                                                l148 = 0i64;
                                                l149 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                l150 = s_i32_0;
                                                ops::i64_store(vm, 0, l150, 0u32, l148)?;
                                                ops::i64_store(vm, 0, l150, 8u32, l149)?;
                                                l151 = l150;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                l152 = s_i32_0;
                                                ops::i32_store8(vm, 0, l152, 0u32, l147)?;
                                                ops::i32_store(vm, 0, l152, 4u32, l151)?;
                                                s_i32_0 = l152;
                                            }
                                        }
                                        l153 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
                                                l154 = s_i32_0;
                                                s_i32_0 = l154;
                                            } else {
                                                s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                                            }
                                        }
                                        l155 = s_i32_0;
                                        s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l155, s_i32_1, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l155, host)?;
                                                l156 = s_i32_0;
                                                'blk_37: {
                                                    if ops::i32_eqz(l6) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l156, host)?;
                                                    }
                                                }
                                                'blk_38: {
                                                    if s_i32_0 != 0 {
                                                        l157 = l18;
                                                        l158 = l19;
                                                        l159 = 1i32;
                                                        l160 = l155;
                                                        s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                                        l161 = s_i32_0;
                                                        l162 = l5;
                                                        l163 = l156;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                        l164 = s_i32_0;
                                                        ops::i32_store(vm, 0, l164, 0u32, l160)?;
                                                        ops::i32_store(vm, 0, l164, 4u32, l161)?;
                                                        ops::i32_store(vm, 0, l164, 8u32, l162)?;
                                                        ops::i32_store(vm, 0, l164, 12u32, l163)?;
                                                        l165 = l164;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                                        l166 = s_i32_0;
                                                        ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                                                        ops::i32_store(vm, 0, l166, 4u32, 1i32)?;
                                                        ops::i32_store(vm, 0, l166, 8u32, 1i32)?;
                                                        ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                                                        ops::i32_store(vm, 0, l166, 16u32, l165)?;
                                                        l167 = l166;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                        l168 = s_i32_0;
                                                        ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                                                        ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                                                        l169 = l168;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                                        l170 = s_i32_0;
                                                        ops::i32_store(vm, 0, l170, 0u32, l157)?;
                                                        ops::i32_store(vm, 0, l170, 4u32, l158)?;
                                                        ops::i32_store8(vm, 0, l170, 8u32, l159)?;
                                                        ops::i32_store(vm, 0, l170, 12u32, l167)?;
                                                        ops::i32_store(vm, 0, l170, 16u32, l169)?;
                                                        l171 = l170;
                                                        return Ok(l171);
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
            }
            l96 = ops::i32_add(l96, 1i32);
            continue 'blk_18;
            break 'blk_18;
        }
    }
    l172 = l18;
    l173 = l19;
    l174 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l175 = s_i32_0;
    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
    l176 = l175;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l177 = s_i32_0;
    ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
    ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
    l178 = l177;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l179 = s_i32_0;
    ops::i32_store(vm, 0, l179, 0u32, l172)?;
    ops::i32_store(vm, 0, l179, 4u32, l173)?;
    ops::i32_store8(vm, 0, l179, 8u32, l174)?;
    ops::i32_store(vm, 0, l179, 12u32, l176)?;
    ops::i32_store(vm, 0, l179, 16u32, l178)?;
    l180 = l179;
    return Ok(l180);
    }

    #[inline(never)]
    pub fn f_fc396371d821(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut l49: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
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
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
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
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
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
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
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
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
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
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l2, l3) != 0 {
            l4 = l0;
            l5 = 0i32;
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 0i32;
            l11 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8223650225854637157i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 6566361980618432869i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 6729332629242344545i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l4)?;
            ops::i32_store8(vm, 0, l14, 4u32, l5)?;
            ops::i32_store(vm, 0, l14, 8u32, l9)?;
            ops::i32_store8(vm, 0, l14, 12u32, l10)?;
            ops::i64_store(vm, 0, l14, 16u32, l11)?;
            ops::i32_store(vm, 0, l14, 24u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = l0;
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l2, l19, host)?;
    l20 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l16, l20, s_i32_2, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = l16;
            l23 = 0i32;
            l24 = 1114112i64;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            l28 = 0i32;
            l29 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l22)?;
            ops::i32_store8(vm, 0, l31, 4u32, l23)?;
            ops::i32_store(vm, 0, l31, 8u32, l27)?;
            ops::i32_store8(vm, 0, l31, 12u32, l28)?;
            ops::i64_store(vm, 0, l31, 16u32, l29)?;
            ops::i32_store(vm, 0, l31, 24u32, l30)?;
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l33 = ops::i64_add(l2, 1i64);
            'blk_4: {
                if ops::i64_ge_u(l33, l3) != 0 {
                    l34 = l16;
                    l35 = 0i32;
                    l36 = 1114112i64;
                    l37 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    l40 = 1i32;
                    l41 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 35i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 35i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l42, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l42, 24u32, 2320819672387372064i64)?;
                    ops::i64_store(vm, 0, l42, 32u32, 7575166106581824357i64)?;
                    ops::i64_store(vm, 0, l42, 40u32, 6876274751704866926i64)?;
                    ops::i32_store8(vm, 0, l42, 48u32, 100i32)?;
                    ops::i32_store8(vm, 0, l42, 49u32, 99i32)?;
                    ops::i32_store8(vm, 0, l42, 50u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l42, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l44, 4u32, l35)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l44, 8u32, l39)?;
                    ops::i32_store8(vm, 0, l44, 12u32, l40)?;
                    ops::i64_store(vm, 0, l44, 16u32, l41)?;
                    ops::i32_store(vm, 0, l44, 24u32, l43)?;
                    l45 = l44;
                    return Ok(l45);
                } else {
                }
            }
            l46 = l16;
            l47 = 1i32;
            l48 = 1114112i64;
            l49 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_2;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l33, l50, host)?;
            l51 = s_i32_0;
            l52 = 1i32;
            l53 = ops::i64_add(l33, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l46)?;
            ops::i32_store8(vm, 0, l56, 4u32, l47)?;
            ops::i32_store(vm, 0, l56, 8u32, l51)?;
            ops::i32_store8(vm, 0, l56, 12u32, l52)?;
            ops::i64_store(vm, 0, l56, 16u32, l53)?;
            ops::i32_store(vm, 0, l56, 24u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l16, l20, s_i32_2, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l59 = l16;
            l60 = 0i32;
            l61 = 1114112i64;
            l62 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i64_store(vm, 0, l63, 0u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            l65 = 0i32;
            l66 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l59)?;
            ops::i32_store8(vm, 0, l68, 4u32, l60)?;
            ops::i32_store(vm, 0, l68, 8u32, l64)?;
            ops::i32_store8(vm, 0, l68, 12u32, l65)?;
            ops::i64_store(vm, 0, l68, 16u32, l66)?;
            ops::i32_store(vm, 0, l68, 24u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 5u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l70 = ops::i64_add(l2, 1i64);
            'blk_7: {
                if ops::i64_ge_u(l70, l3) != 0 {
                    l71 = l16;
                    l72 = 0i32;
                    l73 = 1114112i64;
                    l74 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    l77 = 1i32;
                    l78 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l79, 24u32, 4121693274847265824i64)?;
                    ops::i64_store(vm, 0, l79, 32u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l79, 40u32, 7885649434038529641i64)?;
                    ops::i32_store8(vm, 0, l79, 48u32, 95i32)?;
                    ops::i32_store8(vm, 0, l79, 49u32, 100i32)?;
                    ops::i32_store8(vm, 0, l79, 50u32, 99i32)?;
                    ops::i32_store8(vm, 0, l79, 51u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l79, host)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l81, 4u32, l72)?;
                    ops::i32_store(vm, 0, l81, 8u32, l76)?;
                    ops::i32_store8(vm, 0, l81, 12u32, l77)?;
                    ops::i64_store(vm, 0, l81, 16u32, l78)?;
                    ops::i32_store(vm, 0, l81, 24u32, l80)?;
                    l82 = l81;
                    return Ok(l82);
                } else {
                }
            }
            l83 = 1114112i64;
            l84 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l85 = s_i32_2;
            ops::i64_store(vm, 0, l85, 0u32, l83)?;
            ops::i64_store(vm, 0, l85, 8u32, l84)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l70, l85, host)?;
            l86 = s_i32_0;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l16, l86, s_i32_2, host)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l88 = l16;
                    l89 = 0i32;
                    l90 = 1114112i64;
                    l91 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i64_store(vm, 0, l92, 0u32, l90)?;
                    ops::i64_store(vm, 0, l92, 8u32, l91)?;
                    l93 = l92;
                    l94 = 1i32;
                    l95 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
                    l96 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, l88)?;
                    ops::i32_store8(vm, 0, l97, 4u32, l89)?;
                    ops::i32_store(vm, 0, l97, 8u32, l93)?;
                    ops::i32_store8(vm, 0, l97, 12u32, l94)?;
                    ops::i64_store(vm, 0, l97, 16u32, l95)?;
                    ops::i32_store(vm, 0, l97, 24u32, l96)?;
                    l98 = l97;
                    return Ok(l98);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 5u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l99 = ops::i64_add(l2, 2i64);
                    vm.deduct_1(host)?;
                    'blk_10: {
                        if ops::i64_ge_u(l99, l3) != 0 {
                            l100 = l16;
                            l101 = 0i32;
                            l102 = 1114112i64;
                            l103 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i64_store(vm, 0, l104, 0u32, l102)?;
                            ops::i64_store(vm, 0, l104, 8u32, l103)?;
                            l105 = l104;
                            l106 = 1i32;
                            l107 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 23i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 23i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l108, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l108, 24u32, 4121693274847265824i64)?;
                            ops::i32_store8(vm, 0, l108, 32u32, 32i32)?;
                            ops::i32_store8(vm, 0, l108, 33u32, 50i32)?;
                            ops::i32_store8(vm, 0, l108, 34u32, 53i32)?;
                            ops::i32_store8(vm, 0, l108, 35u32, 53i32)?;
                            ops::i32_store8(vm, 0, l108, 36u32, 32i32)?;
                            ops::i32_store8(vm, 0, l108, 37u32, 101i32)?;
                            ops::i32_store8(vm, 0, l108, 38u32, 115i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
                            l109 = s_i32_1;
                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                            ops::i32_store(vm, 0, l109, 4u32, 17i32)?;
                            ops::i32_store(vm, 0, l109, 8u32, 17i32)?;
                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l109, 16u32, 2336920844513599843i64)?;
                            ops::i64_store(vm, 0, l109, 24u32, 7161954231051903323i64)?;
                            ops::i32_store8(vm, 0, l109, 32u32, 93i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l108, l109, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l110 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, l100)?;
                            ops::i32_store8(vm, 0, l111, 4u32, l101)?;
                            ops::i32_store(vm, 0, l111, 8u32, l105)?;
                            ops::i32_store8(vm, 0, l111, 12u32, l106)?;
                            ops::i64_store(vm, 0, l111, 16u32, l107)?;
                            ops::i32_store(vm, 0, l111, 24u32, l110)?;
                            l112 = l111;
                            return Ok(l112);
                        } else {
                        }
                    }
                    l113 = l16;
                    l114 = 1i32;
                    l115 = 1114112i64;
                    l116 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l117 = s_i32_2;
                    ops::i64_store(vm, 0, l117, 0u32, l115)?;
                    ops::i64_store(vm, 0, l117, 8u32, l116)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l99, l117, host)?;
                    l118 = s_i32_0;
                    l119 = 1i32;
                    l120 = ops::i64_add(l99, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l121 = s_i32_0;
                    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                    ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                    l122 = l121;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l123 = s_i32_0;
                    ops::i32_store(vm, 0, l123, 0u32, l113)?;
                    ops::i32_store8(vm, 0, l123, 4u32, l114)?;
                    ops::i32_store(vm, 0, l123, 8u32, l118)?;
                    ops::i32_store8(vm, 0, l123, 12u32, l119)?;
                    ops::i64_store(vm, 0, l123, 16u32, l120)?;
                    ops::i32_store(vm, 0, l123, 24u32, l122)?;
                    l124 = l123;
                    return Ok(l124);
                } else {
                }
            }
            l125 = l16;
            l126 = 1i32;
            l127 = l86;
            vm.deduct_1(host)?;
            l128 = 1i32;
            l129 = ops::i64_add(l70, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, l125)?;
            ops::i32_store8(vm, 0, l132, 4u32, l126)?;
            ops::i32_store(vm, 0, l132, 8u32, l127)?;
            ops::i32_store8(vm, 0, l132, 12u32, l128)?;
            ops::i64_store(vm, 0, l132, 16u32, l129)?;
            ops::i32_store(vm, 0, l132, 24u32, l131)?;
            l133 = l132;
            return Ok(l133);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l16, l20, s_i32_2, host)?;
    l134 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l134, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l134, 4u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l135 = l16;
            l136 = 0i32;
            l137 = 1114112i64;
            l138 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l139 = s_i32_0;
            ops::i64_store(vm, 0, l139, 0u32, l137)?;
            ops::i64_store(vm, 0, l139, 8u32, l138)?;
            l140 = l139;
            l141 = 0i32;
            l142 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l134, 8u32)?;
            l143 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l144 = s_i32_0;
            ops::i32_store(vm, 0, l144, 0u32, l135)?;
            ops::i32_store8(vm, 0, l144, 4u32, l136)?;
            ops::i32_store(vm, 0, l144, 8u32, l140)?;
            ops::i32_store8(vm, 0, l144, 12u32, l141)?;
            ops::i64_store(vm, 0, l144, 16u32, l142)?;
            ops::i32_store(vm, 0, l144, 24u32, l143)?;
            l145 = l144;
            return Ok(l145);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l16, l20, s_i32_2, host)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l146, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l147 = l16;
            l148 = 0i32;
            l149 = 1114112i64;
            l150 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l151 = s_i32_0;
            ops::i64_store(vm, 0, l151, 0u32, l149)?;
            ops::i64_store(vm, 0, l151, 8u32, l150)?;
            l152 = l151;
            l153 = 0i32;
            l154 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l156 = s_i32_0;
            ops::i32_store(vm, 0, l156, 0u32, l147)?;
            ops::i32_store8(vm, 0, l156, 4u32, l148)?;
            ops::i32_store(vm, 0, l156, 8u32, l152)?;
            ops::i32_store8(vm, 0, l156, 12u32, l153)?;
            ops::i64_store(vm, 0, l156, 16u32, l154)?;
            ops::i32_store(vm, 0, l156, 24u32, l155)?;
            l157 = l156;
            return Ok(l157);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l134, 5u32)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 5u32)?;
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l158 = l16;
            l159 = 0i32;
            l160 = 1114112i64;
            l161 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l162 = s_i32_0;
            ops::i64_store(vm, 0, l162, 0u32, l160)?;
            ops::i64_store(vm, 0, l162, 8u32, l161)?;
            l163 = l162;
            l164 = 0i32;
            l165 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 54i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
            ops::i32_store(vm, 0, l166, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l166, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l166, 16u32, 8245933071047814741i64)?;
            ops::i64_store(vm, 0, l166, 24u32, 3273676497925465460i64)?;
            ops::i64_store(vm, 0, l166, 32u32, 4909032898292577377i64)?;
            ops::i64_store(vm, 0, l166, 40u32, 8386084175990038627i64)?;
            ops::i32_store8(vm, 0, l166, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l166, 49u32, 109i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l166, 50u32, 95i32)?;
            ops::i32_store8(vm, 0, l166, 51u32, 100i32)?;
            ops::i32_store8(vm, 0, l166, 52u32, 99i32)?;
            ops::i32_store8(vm, 0, l166, 53u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l166, host)?;
            l167 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, l158)?;
            ops::i32_store8(vm, 0, l168, 4u32, l159)?;
            ops::i32_store(vm, 0, l168, 8u32, l163)?;
            ops::i32_store8(vm, 0, l168, 12u32, l164)?;
            ops::i64_store(vm, 0, l168, 16u32, l165)?;
            ops::i32_store(vm, 0, l168, 24u32, l167)?;
            l169 = l168;
            return Ok(l169);
        } else {
        }
    }
    l170 = l16;
    l171 = 1i32;
    l172 = l20;
    l173 = 0i32;
    l174 = ops::i64_add(l2, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l175 = s_i32_0;
    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
    l176 = l175;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l177 = s_i32_0;
    ops::i32_store(vm, 0, l177, 0u32, l170)?;
    ops::i32_store8(vm, 0, l177, 4u32, l171)?;
    ops::i32_store(vm, 0, l177, 8u32, l172)?;
    ops::i32_store8(vm, 0, l177, 12u32, l173)?;
    ops::i64_store(vm, 0, l177, 16u32, l174)?;
    ops::i32_store(vm, 0, l177, 24u32, l176)?;
    l178 = l177;
    return Ok(l178);
    }

    #[inline(never)]
    pub fn f_bc3e9a34ae60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l3)?;
    ops::i32_store(vm, 0, l7, 20u32, l4)?;
    ops::i32_store(vm, 0, l7, 24u32, l5)?;
    ops::i32_store(vm, 0, l7, 28u32, l6)?;
    l8 = l7;
    l9 = l8;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
            l13 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l13, host)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                l1 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l15 = l1;
                        l16 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l17 = s_i32_0;
                        ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                        ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                        l18 = l17;
                        s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
                        l19 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l20 = s_i32_0;
                        ops::i32_store(vm, 0, l20, 0u32, l15)?;
                        ops::i32_store8(vm, 0, l20, 4u32, l16)?;
                        ops::i32_store(vm, 0, l20, 8u32, l18)?;
                        ops::i32_store(vm, 0, l20, 12u32, l19)?;
                        l21 = l20;
                        return Ok(l21);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l14, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
            }
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l22 = l1;
    l23 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, l22)?;
    ops::i32_store8(vm, 0, l27, 4u32, l23)?;
    ops::i32_store(vm, 0, l27, 8u32, l24)?;
    ops::i32_store(vm, 0, l27, 12u32, l26)?;
    l28 = l27;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_4f91d3af16a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l2 = s_i32_0;
            l3 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l2)?;
            ops::i32_store(vm, 0, l4, 20u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    l6 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_9ad513222a08_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), 1i64);
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, 1i64, l6, host)?;
    l7 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l2, l7, s_i32_2, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l9 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l1;
            l11 = 2i64;
            l12 = l3;
            'blk_3: {
                if ops::i64_le_u(l11, l12) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l12, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l10, l11, l12, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                    l21 = s_i32_0;
                    s_i32_0 = l21;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    s_i32_0 = l22;
                }
            }
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            'blk_6: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 59i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 43i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 43i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l24, 16u32, 2321943403616559940i64)?;
                    ops::i64_store(vm, 0, l24, 24u32, 2319406817122660662i64)?;
                    ops::i64_store(vm, 0, l24, 32u32, 2321659716447383086i64)?;
                    ops::i64_store(vm, 0, l24, 40u32, 8315178084276987250i64)?;
                    ops::i64_store(vm, 0, l24, 48u32, 8031079430874807840i64)?;
                    ops::i32_store8(vm, 0, l24, 56u32, 107i32)?;
                    ops::i32_store8(vm, 0, l24, 57u32, 101i32)?;
                    ops::i32_store8(vm, 0, l24, 58u32, 110i32)?;
                    let __t0 = l24;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, l23, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                    l26 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), 2i64), 2i64), host)?;
            l27 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l27, s_i32_1, host)?;
            l28 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            l31 = s_i32_0;
            l32 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l32, l31) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                    l33 = s_i32_0;
                    'blk_10: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l33, host)?;
                        l34 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                l35 = s_i32_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
                        'blk_12: {
                            if s_i32_0 != 0 {
                                'blk_13: {
                                    if l28 != 0 {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l27, s_i32_1, host)?;
                                    } else {
                                    }
                                }
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l33, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l27, s_i32_1, host)?;
                                l28 = 1i32;
                            } else {
                            }
                        }
                    }
                    l32 = ops::i32_add(l32, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l27, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l27, host)?;
            l36 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 12usize, l2, l1, 1i64, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l38, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l38, 24u32, 2325063711118880622i64)?;
            ops::i64_store(vm, 0, l38, 32u32, 4121110744737541737i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l38, 40u32, 2334382411613223219i64)?;
            ops::i32_store8(vm, 0, l38, 48u32, 114i32)?;
            ops::i32_store8(vm, 0, l38, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l38, 50u32, 97i32)?;
            ops::i32_store8(vm, 0, l38, 51u32, 100i32)?;
            let __t1 = l38;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
    l39 = s_i64_0;
    'blk_15: {
        if ops::i64_ne(ops::i64_add(l39, 1i64), l3) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 63i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 47i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 47i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l40, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 7235380385410004512i64)?;
            ops::i64_store(vm, 0, l40, 32u32, 3546057147940216894i64)?;
            ops::i64_store(vm, 0, l40, 40u32, 3977019458931597368i64)?;
            ops::i64_store(vm, 0, l40, 48u32, 8031110144453522976i64)?;
            ops::i32_store8(vm, 0, l40, 56u32, 107i32)?;
            ops::i32_store8(vm, 0, l40, 57u32, 115i32)?;
            ops::i32_store8(vm, 0, l40, 58u32, 62i32)?;
            ops::i32_store8(vm, 0, l40, 59u32, 32i32)?;
            ops::i32_store8(vm, 0, l40, 60u32, 54i32)?;
            ops::i32_store8(vm, 0, l40, 61u32, 49i32)?;
            ops::i32_store8(vm, 0, l40, 62u32, 56i32)?;
            let __t2 = l40;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t2);
        } else {
        }
    }
    l41 = 1114112i64;
    l42 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_3;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l39, l43, host)?;
    vm.deduct_1(host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, s_i32_2, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l45 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 63i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 47i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 47i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l46, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l46, 24u32, 7235380385410004512i64)?;
            ops::i64_store(vm, 0, l46, 32u32, 3546057147940216894i64)?;
            ops::i64_store(vm, 0, l46, 40u32, 3977019458931597368i64)?;
            ops::i64_store(vm, 0, l46, 48u32, 8031110144453522976i64)?;
            ops::i32_store8(vm, 0, l46, 56u32, 107i32)?;
            ops::i32_store8(vm, 0, l46, 57u32, 115i32)?;
            ops::i32_store8(vm, 0, l46, 58u32, 62i32)?;
            ops::i32_store8(vm, 0, l46, 59u32, 32i32)?;
            ops::i32_store8(vm, 0, l46, 60u32, 54i32)?;
            ops::i32_store8(vm, 0, l46, 61u32, 49i32)?;
            ops::i32_store8(vm, 0, l46, 62u32, 56i32)?;
            let __t3 = l46;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l47, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
            l49 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 16u32, l50)?;
            l52 = l51;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l52));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l47, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 2i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l54 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l54));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 1i32, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l56, 16u32, l55)?;
            l57 = l56;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = ops::i32_load(vm, 0, l53, 8u32)?;
    let __t4 = s_i32_0;
    let __t5 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 17usize, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_9ad513222a08(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9ad513222a08_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_adf2ded24b09(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l6 = s_i32_0;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l6)?;
            ops::i32_store(vm, 0, l8, 20u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    'blk_2: {
        if l4 != 0 {
            l12 = l5;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 16u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l13, host)?;
            l14 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            l15 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 16u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l16, host)?;
            l17 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            l18 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 16u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 16u32, l14)?;
            ops::i32_store(vm, 0, l21, 20u32, l17)?;
            ops::i32_store(vm, 0, l21, 24u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    'blk_3: {
        if l2 != 0 {
            l23 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l24, 16u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l24, host)?;
            l25 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            l26 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l27, host)?;
            l28 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            l29 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 16u32, l29)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l32, 16u32, l25)?;
            ops::i32_store(vm, 0, l32, 20u32, l28)?;
            ops::i32_store(vm, 0, l32, 24u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    l34 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    vm.deduct_1(host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_8f87ece69e6b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l7 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l8 = l9;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, l3, l4, l5, l6, host)?;
    l11 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l16, host)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l18 = l17;
                        return Ok(l18);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                l19 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                l21 = s_i32_0;
                l22 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l22, l21) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
                        l23 = s_i32_0;
                        'blk_7: {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            l24 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l24, host)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l24, host)?;
                                    l8 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l23, host)?;
                                } else {
                                }
                            }
                        }
                        l22 = ops::i32_add(l22, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_9: {
        if l5 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l6, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l25, host)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l7, l25, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l27 = l7;
                            l28 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                            l30 = l29;
                            s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                            l31 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l27)?;
                            ops::i32_store8(vm, 0, l32, 4u32, l28)?;
                            ops::i32_store(vm, 0, l32, 8u32, l30)?;
                            ops::i32_store(vm, 0, l32, 12u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l25, host)?;
                            l8 = s_i32_0;
                            l34 = l25;
                            s_i32_1 = ops::i32_load(vm, 0, l26, 8u32)?;
                            l35 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l36 = s_i32_1;
                            ops::i32_store(vm, 0, l36, 0u32, l34)?;
                            ops::i32_store(vm, 0, l36, 4u32, l35)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l36, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    'blk_14: {
        if l3 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l37, host)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l7, l37, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l39 = l7;
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, l39)?;
                            ops::i32_store8(vm, 0, l44, 4u32, l40)?;
                            ops::i32_store(vm, 0, l44, 8u32, l42)?;
                            ops::i32_store(vm, 0, l44, 12u32, l43)?;
                            l45 = l44;
                            return Ok(l45);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l37, host)?;
                            l8 = s_i32_0;
                            l46 = l37;
                            s_i32_1 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l47 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l48 = s_i32_1;
                            ops::i32_store(vm, 0, l48, 0u32, l46)?;
                            ops::i32_store(vm, 0, l48, 4u32, l47)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l48, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    l49 = l7;
    l50 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l10, host)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    l53 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, l49)?;
    ops::i32_store8(vm, 0, l54, 4u32, l50)?;
    ops::i32_store(vm, 0, l54, 8u32, l51)?;
    ops::i32_store(vm, 0, l54, 12u32, l53)?;
    l55 = l54;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_8db4d60389d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l8 = l0;
    l9 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l10 = s_i32_0;
    'blk_1: {
        if l2 != 0 {
            s_i32_0 = l3;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 16u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    l14 = l13;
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
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l8, l2, l18, l4, l5, l6, l7, host)?;
                l19 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l20 = l8;
                        l21 = l9;
                        l22 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l23 = s_i32_0;
                        ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                        ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                        l24 = l23;
                        s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
                        l25 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                        l26 = s_i32_0;
                        ops::i32_store(vm, 0, l26, 0u32, l20)?;
                        ops::i32_store(vm, 0, l26, 4u32, l21)?;
                        ops::i32_store8(vm, 0, l26, 8u32, l22)?;
                        ops::i32_store(vm, 0, l26, 12u32, l24)?;
                        ops::i32_store(vm, 0, l26, 16u32, l25)?;
                        l27 = l26;
                        return Ok(l27);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                l28 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                l30 = s_i32_0;
                l31 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l31, l30) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                        l32 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                                    l35 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 16u32)?;
                                    l38 = s_i32_0;
                                    l39 = 0i32;
                                    'blk_10: {
                                        if l2 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l35, host)?;
                                            l39 = s_i32_0;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l8, l9, l35, host)?;
                                            l40 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                                            l8 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                            l9 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 8u32)?;
                                            'blk_11: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l41 = l8;
                                                    l42 = l9;
                                                    l43 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l44 = s_i32_0;
                                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                                    l45 = l44;
                                                    s_i32_0 = ops::i32_load(vm, 0, l40, 20u32)?;
                                                    l46 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                    l47 = s_i32_0;
                                                    ops::i32_store(vm, 0, l47, 0u32, l41)?;
                                                    ops::i32_store(vm, 0, l47, 4u32, l42)?;
                                                    ops::i32_store8(vm, 0, l47, 8u32, l43)?;
                                                    ops::i32_store(vm, 0, l47, 12u32, l45)?;
                                                    ops::i32_store(vm, 0, l47, 16u32, l46)?;
                                                    l48 = l47;
                                                    return Ok(l48);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 9u32)?;
                                            l39 = s_i32_0;
                                        }
                                    }
                                    l49 = l39;
                                    'blk_12: {
                                        if l49 != 0 {
                                            'blk_13: {
                                                if l4 != 0 {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l36, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            l50 = 1114112i64;
                                            l51 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l52 = s_i32_1;
                                            ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                            ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l36, l52, l33, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l5, host)?;
                                            l49 = s_i32_0;
                                        } else {
                                        }
                                    }
                                    'blk_15: {
                                        if l49 != 0 {
                                            'blk_16: {
                                                if l6 != 0 {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l37, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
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
                                            l53 = 1114112i64;
                                            l54 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l55 = s_i32_1;
                                            ops::i64_store(vm, 0, l55, 0u32, l53)?;
                                            ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l37, l55, l33, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l7, host)?;
                                            l49 = s_i32_0;
                                        } else {
                                        }
                                    }
                                    'blk_18: {
                                        if l49 != 0 {
                                            'blk_19: {
                                                if l4 != 0 {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l36, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l38, l5, host)?;
                                            l49 = s_i32_0;
                                        } else {
                                        }
                                    }
                                    'blk_21: {
                                        if l49 != 0 {
                                            'blk_22: {
                                                if l6 != 0 {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l37, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_23: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l38, l7, host)?;
                                            l49 = s_i32_0;
                                        } else {
                                        }
                                    }
                                    'blk_24: {
                                        if l49 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l8, l33, host)?;
                                            l56 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                            l8 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
                                            'blk_25: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l57 = l8;
                                                    l58 = l9;
                                                    l59 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l60 = s_i32_0;
                                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                                    l61 = l60;
                                                    s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                                                    l62 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                    l63 = s_i32_0;
                                                    ops::i32_store(vm, 0, l63, 0u32, l57)?;
                                                    ops::i32_store(vm, 0, l63, 4u32, l58)?;
                                                    ops::i32_store8(vm, 0, l63, 8u32, l59)?;
                                                    ops::i32_store(vm, 0, l63, 12u32, l61)?;
                                                    ops::i32_store(vm, 0, l63, 16u32, l62)?;
                                                    l64 = l63;
                                                    return Ok(l64);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 5u32)?;
                                            'blk_26: {
                                                if s_i32_0 != 0 {
                                                    vm.deduct_1(host)?;
                                                    'blk_27: {
                                                        if l4 != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l36, s_i32_1, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    l65 = s_i32_0;
                                                    'blk_28: {
                                                        if l6 != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l37, s_i32_1, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    l66 = s_i32_0;
                                                    'blk_29: {
                                                        if l65 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = l66;
                                                        }
                                                    }
                                                    'blk_30: {
                                                        if s_i32_0 != 0 {
                                                            'blk_31: {
                                                                if l65 != 0 {
                                                                    s_i32_0 = l5;
                                                                } else {
                                                                    s_i32_0 = l7;
                                                                }
                                                            }
                                                            l67 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l38, l67, host)?;
                                                            'blk_32: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l36, l67, l33, host)?;
                                                                    l68 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l37, l67, l33, host)?;
                                                                    l69 = s_i32_0;
                                                                    'blk_33: {
                                                                        if ops::i32_eqz(l4) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l68, l5, host)?;
                                                                        }
                                                                    }
                                                                    'blk_34: {
                                                                        if s_i32_0 != 0 {
                                                                            'blk_35: {
                                                                                if ops::i32_eqz(l6) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l69, l7, host)?;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_36: {
                                                                        if s_i32_0 != 0 {
                                                                            l70 = l33;
                                                                            l71 = l35;
                                                                            l72 = l68;
                                                                            l73 = l69;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                            l74 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l74, 0u32, l70)?;
                                                                            ops::i32_store(vm, 0, l74, 4u32, l71)?;
                                                                            ops::i32_store(vm, 0, l74, 8u32, l72)?;
                                                                            ops::i32_store(vm, 0, l74, 12u32, l73)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l10, l74, host)?;
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                            l75 = l38;
                                                            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
                                                            l76 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                                            l77 = s_i32_0;
                                                            l78 = 0i32;
                                                            'blk_37: {
                                                                'blk_38: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_ge_u(l78, l77) != 0 {
                                                                        break 'blk_37;
                                                                    }
                                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l76, ops::i32_mul(l78, 4i32)), 0u32)?;
                                                                    l79 = s_i32_0;
                                                                    'blk_39: {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                                        l80 = s_i32_0;
                                                                        s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                                        l81 = s_i32_0;
                                                                        'blk_40: {
                                                                            'blk_41: loop {
                                                                                vm.deduct_1(host)?;
                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l80, l81, host)?;
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    break 'blk_40;
                                                                                }
                                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l80, host)?;
                                                                                l82 = s_i32_0;
                                                                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l36, l82, l33, host)?;
                                                                                l83 = s_i32_0;
                                                                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l37, l82, l33, host)?;
                                                                                l84 = s_i32_0;
                                                                                'blk_42: {
                                                                                    if ops::i32_eqz(l4) != 0 {
                                                                                        s_i32_0 = 1i32;
                                                                                    } else {
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l83, l5, host)?;
                                                                                    }
                                                                                }
                                                                                'blk_43: {
                                                                                    if s_i32_0 != 0 {
                                                                                        'blk_44: {
                                                                                            if ops::i32_eqz(l6) != 0 {
                                                                                                s_i32_0 = 1i32;
                                                                                            } else {
                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l84, l7, host)?;
                                                                                            }
                                                                                        }
                                                                                    } else {
                                                                                        s_i32_0 = 0i32;
                                                                                    }
                                                                                }
                                                                                'blk_45: {
                                                                                    if s_i32_0 != 0 {
                                                                                        l85 = l33;
                                                                                        l86 = l35;
                                                                                        l87 = l83;
                                                                                        l88 = l84;
                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                        l89 = s_i32_1;
                                                                                        ops::i32_store(vm, 0, l89, 0u32, l85)?;
                                                                                        ops::i32_store(vm, 0, l89, 4u32, l86)?;
                                                                                        ops::i32_store(vm, 0, l89, 8u32, l87)?;
                                                                                        ops::i32_store(vm, 0, l89, 12u32, l88)?;
                                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l10, l89, host)?;
                                                                                    } else {
                                                                                    }
                                                                                }
                                                                                l90 = 1i64;
                                                                                l91 = 0i64;
                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                l92 = s_i32_1;
                                                                                ops::i64_store(vm, 0, l92, 0u32, l90)?;
                                                                                ops::i64_store(vm, 0, l92, 8u32, l91)?;
                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l80, l92, host)?;
                                                                                l80 = s_i32_0;
                                                                                continue 'blk_41;
                                                                                break 'blk_41;
                                                                            }
                                                                        }
                                                                    }
                                                                    l78 = ops::i32_add(l78, 1i32);
                                                                    continue 'blk_38;
                                                                    break 'blk_38;
                                                                }
                                                            }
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
                        vm.deduct_1(host)?;
                        l31 = ops::i32_add(l31, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l93 = l8;
    l94 = l9;
    l95 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l10, host)?;
    l96 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    l98 = l97;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, l93)?;
    ops::i32_store(vm, 0, l99, 4u32, l94)?;
    ops::i32_store8(vm, 0, l99, 8u32, l95)?;
    ops::i32_store(vm, 0, l99, 12u32, l96)?;
    ops::i32_store(vm, 0, l99, 16u32, l98)?;
    l100 = l99;
    return Ok(l100);
    }

    #[inline(never)]
    pub fn f_d8370efc43f9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l3, 16u32, 7152877814187846981i64)?;
            ops::i64_store(vm, 0, l3, 24u32, 8462580604850483488i64)?;
            ops::i32_store8(vm, 0, l3, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l3, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l3, 34u32, 121i32)?;
            let __t0 = l3;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    l4 = l0;
    l5 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 3usize, l4, l2, 0i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 66i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 7309464380103615862i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 2336920844496691570i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 2321943403616559940i64)?;
            ops::i64_store(vm, 0, l7, 48u32, 7957695015158572402i64)?;
            ops::i64_store(vm, 0, l7, 56u32, 7310873954244716659i64)?;
            ops::i32_store8(vm, 0, l7, 64u32, 114i32)?;
            ops::i32_store8(vm, 0, l7, 65u32, 121i32)?;
            let __t1 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
        } else {
        }
    }
    l8 = 1i32;
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l9 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l13 = l14;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 12u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l6, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, s_i32_2, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
                    l16 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 5u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l8 = 0i32;
                } else {
                }
            }
        } else {
        }
    }
    'blk_6: {
        if l8 != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l6, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, s_i32_2, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 8u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 20u32)?;
                    l18 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 9u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 8245933071047814741i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 3539938451365586292i64)?;
                    ops::i64_store(vm, 0, l19, 32u32, 8243123821703934777i64)?;
                    ops::i32_store8(vm, 0, l19, 40u32, 121i32)?;
                    ops::i32_store8(vm, 0, l19, 41u32, 32i32)?;
                    ops::i32_store8(vm, 0, l19, 42u32, 104i32)?;
                    ops::i32_store8(vm, 0, l19, 43u32, 101i32)?;
                    ops::i32_store8(vm, 0, l19, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l19, 45u32, 100i32)?;
                    let __t2 = l19;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 16u32)?;
            l13 = s_i32_0;
        } else {
        }
    }
    s_i64_2 = ops::i64_load(vm, 0, l6, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 3usize, l4, l2, s_i64_2, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l21, 24u32, 2338603393739814259i64)?;
            ops::i64_store(vm, 0, l21, 32u32, 2334111871694893167i64)?;
            ops::i64_store(vm, 0, l21, 40u32, 4121110744737541737i64)?;
            ops::i64_store(vm, 0, l21, 48u32, 8751168581017811251i64)?;
            let __t3 = l21;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i64_2 = ops::i64_load(vm, 0, l20, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 3usize, l4, l2, s_i64_2, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 55i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 8007528107716797039i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 7575164998481241456i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 3691035384780955758i64)?;
            ops::i32_store8(vm, 0, l23, 48u32, 57i32)?;
            ops::i32_store8(vm, 0, l23, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l23, 50u32, 113i32)?;
            ops::i32_store8(vm, 0, l23, 51u32, 117i32)?;
            ops::i32_store8(vm, 0, l23, 52u32, 101i32)?;
            ops::i32_store8(vm, 0, l23, 53u32, 114i32)?;
            ops::i32_store8(vm, 0, l23, 54u32, 121i32)?;
            let __t4 = l23;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l22, 16u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_11: {
        if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 59i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 43i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 43i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l24, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l24, 40u32, 7152877766753416046i64)?;
            ops::i64_store(vm, 0, l24, 48u32, 8462580604850483488i64)?;
            ops::i32_store8(vm, 0, l24, 56u32, 101i32)?;
            ops::i32_store8(vm, 0, l24, 57u32, 114i32)?;
            ops::i32_store8(vm, 0, l24, 58u32, 121i32)?;
            let __t5 = l24;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
        } else {
        }
    }
    l25 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 12u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l20, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, s_i32_2, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    l27 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l27));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 5u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l25 = 0i32;
                } else {
                }
            }
        } else {
        }
    }
    l28 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 12u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l22, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, s_i32_2, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                    l30 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 5u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l28 = 0i32;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l33 = s_i32_0;
    'blk_18: {
        if l8 != 0 {
            s_i32_0 = l13;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 16u32, l34)?;
            s_i32_0 = l35;
        }
    }
    l36 = s_i32_0;
    l37 = l36;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
    l39 = s_i32_0;
    l40 = 0i32;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l40, l39) != 0 {
                break 'blk_19;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l38, ops::i32_mul(l40, 4i32)), 0u32)?;
            l41 = s_i32_0;
            'blk_21: {
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 3i64, host)?;
                l42 = s_i32_0;
                'blk_22: {
                    if l8 != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l42, l41, host)?;
                    } else {
                    }
                }
                'blk_23: {
                    if l25 != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l42, l31, host)?;
                    } else {
                    }
                }
                'blk_24: {
                    if l28 != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l42, l32, host)?;
                    } else {
                    }
                }
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l42, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
                l43 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                'blk_25: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                        l44 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                l47 = s_i32_0;
                l48 = 0i32;
                'blk_26: {
                    'blk_27: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l48, l47) != 0 {
                            break 'blk_26;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                        l49 = s_i32_0;
                        'blk_28: {
                            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    'blk_30: {
                                        if ops::i32_eqz(l25) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l31, host)?;
                                        }
                                    }
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            'blk_32: {
                                                if ops::i32_eqz(l28) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l32, host)?;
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
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l51 = 0i32;
                                    'blk_34: {
                                        if l8 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l13, s_i32_1, host)?;
                                            l51 = s_i32_0;
                                        } else {
                                            s_i32_2 = ops::i32_load(vm, 0, l50, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, s_i32_2, host)?;
                                            l52 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                                            l4 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                                            l5 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 8u32)?;
                                            'blk_35: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l52, 20u32)?;
                                                    l53 = s_i32_0;
                                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 9u32)?;
                                            l51 = s_i32_0;
                                        }
                                    }
                                    'blk_36: {
                                        if l51 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l49, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, s_i32_1, host)?;
                                            l54 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                                            l4 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
                                            'blk_37: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                                                    l55 = s_i32_0;
                                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 5u32)?;
                                            'blk_38: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l49, 0u32)?;
                                                    l56 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
                                                    l57 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l50, 8u32)?;
                                                    l58 = s_i32_1;
                                                    s_i32_1 = ops::i32_load(vm, 0, l50, 12u32)?;
                                                    l59 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l60 = s_i32_1;
                                                    ops::i32_store(vm, 0, l60, 0u32, l56)?;
                                                    ops::i32_store(vm, 0, l60, 4u32, l57)?;
                                                    ops::i32_store(vm, 0, l60, 8u32, l58)?;
                                                    ops::i32_store(vm, 0, l60, 12u32, l59)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l33, l60, host)?;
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
                        l48 = ops::i32_add(l48, 1i32);
                        continue 'blk_27;
                        break 'blk_27;
                    }
                }
            }
            l40 = ops::i32_add(l40, 1i32);
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l4, l5, l8, l13, l25, l31, l28, l32, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 8u32)?;
    'blk_39: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l61, 16u32)?;
            l62 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l61, 12u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l33, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l33, host)?;
    l63 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l4, l5, l8, l9, l25, l31, l28, l32, l63, host)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 8u32)?;
    'blk_40: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l64, 16u32)?;
            l65 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l64, 12u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l63, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
    l66 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
    'blk_41: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l67 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l67)?;
            ops::i32_store(vm, 0, l69, 20u32, l68)?;
            l70 = l69;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l70));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l4, host)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l71, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l71, 4u32)?;
    'blk_42: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l71, 12u32)?;
            l72 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l71, 8u32)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_add(ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), 7i64), 2i64), host)?;
    l74 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
    l75 = 0i64;
    'blk_43: {
        'blk_44: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l75, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_43;
            }
            'blk_45: {
                if ops::i64_gt_u(l75, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
                } else {
                }
            }
            l76 = l66;
            l77 = l75;
            s_i32_1 = ops::i32_load(vm, 0, l76, 4u32)?;
            'blk_46: {
                if ops::i64_lt_u(l77, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l78 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l76, l77, host)?;
                    l79 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                    ops::i32_store(vm, 0, l80, 4u32, l79)?;
                    s_i32_0 = l80;
                } else {
                    l81 = 0i32;
                    l82 = 0i64;
                    l83 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i64_store(vm, 0, l84, 0u32, l82)?;
                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    l86 = 0i64;
                    l87 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    l90 = 0i64;
                    l91 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i64_store(vm, 0, l92, 0u32, l90)?;
                    ops::i64_store(vm, 0, l92, 8u32, l91)?;
                    l93 = l92;
                    l94 = 0i64;
                    l95 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i64_store(vm, 0, l96, 0u32, l94)?;
                    ops::i64_store(vm, 0, l96, 8u32, l95)?;
                    l97 = l96;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l85)?;
                    ops::i32_store(vm, 0, l98, 4u32, l89)?;
                    ops::i32_store(vm, 0, l98, 8u32, l93)?;
                    ops::i32_store(vm, 0, l98, 12u32, l97)?;
                    l99 = l98;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store8(vm, 0, l100, 0u32, l81)?;
                    ops::i32_store(vm, 0, l100, 4u32, l99)?;
                    s_i32_0 = l100;
                }
            }
            l101 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
            'blk_47: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                    l102 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l102, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l102, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l102, 8u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l73, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l74, s_i32_1, host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l102, 12u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l73, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l74, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
                } else {
                }
            }
            l75 = ops::i64_add(l75, 1i64);
            continue 'blk_44;
            break 'blk_44;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l74, host)?;
    l103 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l103));
    }

    #[inline(never)]
    pub fn f_d8370efc43f9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d8370efc43f9_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_42722620d609_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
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
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l1 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
            ops::i32_store(vm, 0, l1, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l1, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l1, 16u32, 7152877814187846981i64)?;
            ops::i64_store(vm, 0, l1, 24u32, 8462580604850483488i64)?;
            ops::i32_store8(vm, 0, l1, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l1, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l1, 34u32, 121i32)?;
            let __t0 = l1;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = l0;
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_2;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, 0i64, l7, host)?;
    l8 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l8, s_i32_2, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l2 = s_i32_0;
    l3 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l10 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l11, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l11, 24u32, 8079511831818822468i64)?;
                    ops::i64_store(vm, 0, l11, 32u32, 8242558622331006569i64)?;
                    ops::i64_store(vm, 0, l11, 40u32, 7575175998026838121i64)?;
                    ops::i64_store(vm, 0, l11, 48u32, 3691035384780955758i64)?;
                    ops::i32_store8(vm, 0, l11, 56u32, 56i32)?;
                    let __t1 = l11;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
                } else {
                }
            }
            l12 = 1114112i64;
            l13 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_3;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, 1i64, l14, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, s_i32_1, s_i32_2, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
                    l16 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 5u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 42i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 42i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l17, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l17, 24u32, 2319692690148770848i64)?;
                    ops::i64_store(vm, 0, l17, 32u32, 7166182913848797552i64)?;
                    ops::i64_store(vm, 0, l17, 40u32, 2336927755367639410i64)?;
                    ops::i64_store(vm, 0, l17, 48u32, 4121110744737541737i64)?;
                    ops::i32_store8(vm, 0, l17, 56u32, 51i32)?;
                    ops::i32_store8(vm, 0, l17, 57u32, 56i32)?;
                    let __t2 = l17;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 6usize, l2, l4, 2i64, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 7306087014282979696i64)?;
                    ops::i64_store(vm, 0, l19, 32u32, 4909044991625808160i64)?;
                    ops::i32_store8(vm, 0, l19, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l19, 41u32, 32i32)?;
                    ops::i32_store8(vm, 0, l19, 42u32, 49i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l19, 43u32, 57i32)?;
                    ops::i32_store8(vm, 0, l19, 44u32, 51i32)?;
                    ops::i32_store8(vm, 0, l19, 45u32, 56i32)?;
                    let __t3 = l19;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l18, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l2, s_i32_1, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    l21 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l3 = s_i32_0;
            l22 = l4;
            s_i64_0 = ops::i64_load(vm, 0, l18, 16u32)?;
            l23 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l24 = ops::i64_extend_i32_u(s_i32_0);
            'blk_9: {
                if ops::i64_le_u(l23, l24) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l24, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l25 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l22, l23, l24, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    s_i32_0 = l27;
                } else {
                    vm.deduct_1(host)?;
                    l28 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = l33;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    s_i32_0 = l34;
                }
            }
            l4 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_12: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 45i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 8462580880822529349i64)?;
            ops::i64_store(vm, 0, l35, 24u32, 7310580662471848549i64)?;
            ops::i64_store(vm, 0, l35, 32u32, 3691035384780955762i64)?;
            ops::i32_store8(vm, 0, l35, 40u32, 56i32)?;
            ops::i32_store8(vm, 0, l35, 41u32, 32i32)?;
            ops::i32_store8(vm, 0, l35, 42u32, 112i32)?;
            ops::i32_store8(vm, 0, l35, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l35, 44u32, 110i32)?;
            let __t4 = l35;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
        } else {
        }
    }
    l36 = 1114112i64;
    l37 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l38 = s_i32_3;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, 0i64, l38, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, s_i32_2, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l40 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 5u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l41 = l4;
            l42 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l43 = ops::i64_extend_i32_u(s_i32_0);
            'blk_15: {
                if ops::i64_le_u(l42, l43) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l43, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    l44 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l41, l42, l43, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                    ops::i32_store(vm, 0, l46, 4u32, l45)?;
                    s_i32_0 = l46;
                } else {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                    s_i32_0 = l50;
                }
            }
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                    l52 = s_i32_0;
                    s_i32_0 = l52;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    s_i32_0 = l53;
                }
            }
            l4 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_18: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            l54 = 1114112i64;
            vm.deduct_1(host)?;
            l55 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_3;
            ops::i64_store(vm, 0, l56, 0u32, l54)?;
            ops::i64_store(vm, 0, l56, 8u32, l55)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, 0i64, l56, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, s_i32_2, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                    l58 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
                } else {
                }
            }
            l59 = 1114112i64;
            l60 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l61 = s_i32_3;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, 1i64, l61, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, s_i32_2, host)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                    l63 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 5u32)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                            l65 = s_i32_0;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                    l66 = s_i32_0;
                    l67 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
                    'blk_24: {
                        if ops::i64_lt_u(l67, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l68 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l66, l67, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                            ops::i32_store(vm, 0, l70, 4u32, l69)?;
                            s_i32_0 = l70;
                        } else {
                            l71 = 0i32;
                            l72 = 0i64;
                            l73 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i64_store(vm, 0, l74, 0u32, l72)?;
                            ops::i64_store(vm, 0, l74, 8u32, l73)?;
                            l75 = l74;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store8(vm, 0, l76, 0u32, l71)?;
                            ops::i32_store(vm, 0, l76, 4u32, l75)?;
                            s_i32_0 = l76;
                        }
                    }
                    l77 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                            l78 = s_i32_0;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l79 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l78, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l81, 16u32, l79)?;
                            ops::i32_store(vm, 0, l81, 20u32, l80)?;
                            s_i32_0 = l81;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l83, 16u32, l82)?;
                            s_i32_0 = l83;
                        }
                    }
                    l84 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l84));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_26: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            vm.deduct_1(host)?;
            l85 = 1114112i64;
            l86 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l87 = s_i32_3;
            ops::i64_store(vm, 0, l87, 0u32, l85)?;
            ops::i64_store(vm, 0, l87, 8u32, l86)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, 0i64, l87, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, s_i32_2, host)?;
            l88 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l88, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 4u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l88, 8u32)?;
                    l89 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l89));
                } else {
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l4, 4u32)?;
            l90 = 1114112i64;
            l91 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l92 = s_i32_3;
            ops::i64_store(vm, 0, l92, 0u32, l90)?;
            ops::i64_store(vm, 0, l92, 8u32, l91)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, ops::i64_sub(ops::i64_extend_i32_u(s_i32_2), 1i64), l92, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, s_i32_2, host)?;
            l93 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l93, 4u32)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l93, 8u32)?;
                    l94 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l94));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 5u32)?;
            'blk_29: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l93, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_30: {
                if s_i32_0 != 0 {
                    let __t5 = l3;
                    let __t6 = l4;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 13usize, __t5, __t6);
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    let __t7 = l3;
    let __t8 = l2;
    let __t9 = l4;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 14usize, __t7, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_42722620d609(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_42722620d609_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2a2bc413e944_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l2 = s_i32_0;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l2, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l2, 24u32, 7575131901493780580i64)?;
            ops::i64_store(vm, 0, l2, 32u32, 3691035384780955758i64)?;
            ops::i32_store8(vm, 0, l2, 40u32, 57i32)?;
            ops::i32_store8(vm, 0, l2, 41u32, 32i32)?;
            ops::i32_store8(vm, 0, l2, 42u32, 113i32)?;
            ops::i32_store8(vm, 0, l2, 43u32, 117i32)?;
            ops::i32_store8(vm, 0, l2, 44u32, 101i32)?;
            ops::i32_store8(vm, 0, l2, 45u32, 114i32)?;
            ops::i32_store8(vm, 0, l2, 46u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    let __t1 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
    }

    #[inline(never)]
    pub fn f_2a2bc413e944(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2a2bc413e944_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_76a9d0cc32a1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_76a9d0cc32a1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_76a9d0cc32a1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_774b4930254a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            s_i32_0 = l4;
        }
    }
    l5 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
    }

    #[inline(never)]
    pub fn f_774b4930254a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_774b4930254a_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_416b4c56c8b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, l1) != 0 {
            return Ok(1i32);
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(ops::i32_eq(s_i32_0, s_i32_1)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 8u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    return Ok(1i32);
    }

}
