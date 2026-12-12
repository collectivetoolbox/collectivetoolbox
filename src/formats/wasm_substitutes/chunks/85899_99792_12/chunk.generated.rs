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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_12`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_1dfd2d447d8d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 2334393381065944946i64)?;
            ops::i32_store8(vm, 0, l7, 32u32, 68i32)?;
            ops::i32_store8(vm, 0, l7, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 34u32, 84i32)?;
            ops::i32_store8(vm, 0, l7, 35u32, 70i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l14, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 5u32)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, 0i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 8030516718489137735i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 8316213806932522101i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 7453010377923194144i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 2338616625293586208i64)?;
            ops::i32_store8(vm, 0, l28, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l28, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l28, 50u32, 112i32)?;
            ops::i32_store8(vm, 0, l28, 51u32, 117i32)?;
            ops::i32_store8(vm, 0, l28, 52u32, 98i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 23i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7021161508090636652i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 2338042707150987634i64)?;
            ops::i32_store8(vm, 0, l29, 32u32, 114i32)?;
            ops::i32_store8(vm, 0, l29, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l29, 34u32, 117i32)?;
            ops::i32_store8(vm, 0, l29, 35u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 36u32, 105i32)?;
            ops::i32_store8(vm, 0, l29, 37u32, 110i32)?;
            ops::i32_store8(vm, 0, l29, 38u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l25)?;
            ops::i32_store(vm, 0, l31, 4u32, l27)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, 0i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 1i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 8030516718489137735i64)?;
                    ops::i64_store(vm, 0, l36, 24u32, 8316213806932522101i64)?;
                    ops::i64_store(vm, 0, l36, 32u32, 8079564523522977312i64)?;
                    ops::i64_store(vm, 0, l36, 40u32, 7449363159022137973i64)?;
                    ops::i32_store8(vm, 0, l36, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l36, 49u32, 76i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 25i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 25i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 4068209979975283488i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 4068209979843030304i64)?;
                    ops::i64_store(vm, 0, l37, 32u32, 7956018264456437801i64)?;
                    ops::i32_store8(vm, 0, l37, 40u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l36, l37, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l33)?;
                    ops::i32_store(vm, 0, l39, 4u32, l35)?;
                    ops::i32_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l40);
                } else {
                }
            }
            l41 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l41)?;
            ops::i32_store(vm, 0, l45, 4u32, l42)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 2i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 8030516718489137735i64)?;
                    ops::i64_store(vm, 0, l50, 24u32, 8026576055897257077i64)?;
                    ops::i64_store(vm, 0, l50, 32u32, 6998721842871563109i64)?;
                    ops::i64_store(vm, 0, l50, 40u32, 7793514839638631267i64)?;
                    ops::i32_store8(vm, 0, l50, 48u32, 47i32)?;
                    ops::i32_store8(vm, 0, l50, 49u32, 117i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l51 = s_i32_1;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 8444086712080867384i64)?;
                    ops::i64_store(vm, 0, l51, 24u32, 8315180351695628600i64)?;
                    ops::i64_store(vm, 0, l51, 32u32, 8463496726545265440i64)?;
                    ops::i32_store8(vm, 0, l51, 40u32, 114i32)?;
                    ops::i32_store8(vm, 0, l51, 41u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l51, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store8(vm, 0, l53, 0u32, l47)?;
                    ops::i32_store(vm, 0, l53, 4u32, l49)?;
                    ops::i32_store(vm, 0, l53, 8u32, l52)?;
                    l54 = l53;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l54);
                } else {
                }
            }
            l55 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l55)?;
            ops::i32_store(vm, 0, l59, 4u32, l56)?;
            ops::i32_store(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 3i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 4i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l64, 16u32, 8030516718489137735i64)?;
            ops::i64_store(vm, 0, l64, 24u32, 8026576055897257077i64)?;
            ops::i64_store(vm, 0, l64, 32u32, 7214894624985346917i64)?;
            ops::i64_store(vm, 0, l64, 40u32, 6998705362868921189i64)?;
            ops::i32_store8(vm, 0, l64, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l64, 49u32, 40i32)?;
            ops::i32_store8(vm, 0, l64, 50u32, 100i32)?;
            ops::i32_store8(vm, 0, l64, 51u32, 99i32)?;
            ops::i32_store8(vm, 0, l64, 52u32, 115i32)?;
            ops::i32_store8(vm, 0, l64, 53u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l65 = s_i32_1;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l65, 16u32, 2317510353977622061i64)?;
            ops::i64_store(vm, 0, l65, 24u32, 2334393381065944946i64)?;
            ops::i64_store(vm, 0, l65, 32u32, 8247626254411852147i64)?;
            ops::i32_store8(vm, 0, l65, 40u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l64, l65, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l61)?;
            ops::i32_store(vm, 0, l67, 4u32, l63)?;
            ops::i32_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l68);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l17, host)?;
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l70)?;
            ops::i32_store(vm, 0, l74, 4u32, l72)?;
            ops::i32_store(vm, 0, l74, 8u32, l73)?;
            l75 = l74;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l75);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 5u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l76 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l79, 16u32, 7161128523421016398i64)?;
            ops::i64_store(vm, 0, l79, 24u32, 7161901415922868325i64)?;
            ops::i64_store(vm, 0, l79, 32u32, 7935469422924537971i64)?;
            ops::i64_store(vm, 0, l79, 40u32, 8245933105133679727i64)?;
            ops::i32_store8(vm, 0, l79, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l79, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l79, 50u32, 100i32)?;
            ops::i32_store8(vm, 0, l79, 51u32, 101i32)?;
            ops::i32_store8(vm, 0, l79, 52u32, 99i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l80 = s_i32_1;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l80, 16u32, 7152968978357642351i64)?;
            ops::i64_store(vm, 0, l80, 24u32, 7286934622324156020i64)?;
            ops::i64_store(vm, 0, l80, 32u32, 8314564539323474798i64)?;
            ops::i32_store8(vm, 0, l80, 40u32, 68i32)?;
            ops::i32_store8(vm, 0, l80, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l80, 42u32, 116i32)?;
            ops::i32_store8(vm, 0, l80, 43u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l79, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l81 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l76)?;
            ops::i32_store(vm, 0, l82, 4u32, l78)?;
            ops::i32_store(vm, 0, l82, 8u32, l81)?;
            l83 = l82;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l83);
        } else {
        }
    }
    l84 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    vm.deduct_1(host)?;
    l85 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    l87 = l86;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l88 = s_i32_0;
    ops::i32_store8(vm, 0, l88, 0u32, l84)?;
    ops::i32_store(vm, 0, l88, 4u32, l85)?;
    ops::i32_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l89);
    }

    #[inline(never)]
    pub fn f_b9474a5d852f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, l3, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 56i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 40i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 40i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l9, 16u32, 7310593875233369923i64)?;
                    ops::i64_store(vm, 0, l9, 24u32, 7214890184095244402i64)?;
                    ops::i64_store(vm, 0, l9, 32u32, 2338616625293649263i64)?;
                    ops::i64_store(vm, 0, l9, 40u32, 2334397744617317732i64)?;
                    ops::i64_store(vm, 0, l9, 48u32, 7811898643973349473i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 12i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 12i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l10, 16u32, 8462107708318573153i64)?;
                    ops::i32_store8(vm, 0, l10, 24u32, 116i32)?;
                    ops::i32_store8(vm, 0, l10, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l10, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l10, 27u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                }
            }
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            l14 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l12)?;
            ops::i32_store8(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            l17 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l7, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, l2, host)?;
    l20 = s_i32_0;
    l21 = l20;
    l22 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, l21)?;
    ops::i32_store(vm, 0, l23, 4u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_da239eda6724(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l2;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l10, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l10, 17u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                'blk_6: {
                                    if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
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
                        l11 = l4;
                        l12 = 1i32;
                        l13 = 1i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l10, 19u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
                        l15 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
                        l16 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l17 = s_i32_0;
                        ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                        ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                        l18 = l17;
                        l19 = l5;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                        l20 = s_i32_0;
                        ops::i32_store(vm, 0, l20, 0u32, l11)?;
                        ops::i32_store8(vm, 0, l20, 4u32, l12)?;
                        ops::i32_store8(vm, 0, l20, 5u32, l13)?;
                        ops::i32_store8(vm, 0, l20, 6u32, l14)?;
                        ops::i32_store(vm, 0, l20, 8u32, l15)?;
                        ops::i32_store(vm, 0, l20, 12u32, l16)?;
                        ops::i32_store(vm, 0, l20, 16u32, l18)?;
                        ops::i32_store(vm, 0, l20, 20u32, l19)?;
                        l21 = l20;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l21);
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_8: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l23 = l4;
                    l24 = 0i32;
                    l25 = 0i32;
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                    l31 = s_i32_0;
                    l32 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l23)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l24)?;
                    ops::i32_store8(vm, 0, l33, 5u32, l25)?;
                    ops::i32_store8(vm, 0, l33, 6u32, l26)?;
                    ops::i32_store(vm, 0, l33, 8u32, l28)?;
                    ops::i32_store(vm, 0, l33, 12u32, l30)?;
                    ops::i32_store(vm, 0, l33, 16u32, l31)?;
                    ops::i32_store(vm, 0, l33, 20u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l5 = s_i32_0;
        } else {
        }
    }
    l35 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l37 = s_i32_0;
    l38 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l38, l37) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
            l39 = s_i32_0;
            'blk_12: {
                s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                'blk_13: {
                    if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, host)?;
                        l40 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 2i32, host)?;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                l41 = l4;
                                l42 = 0i32;
                                l43 = 0i32;
                                l44 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l45 = s_i32_0;
                                ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                l46 = l45;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                                ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                                l48 = l47;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                l49 = s_i32_0;
                                l50 = l5;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l51 = s_i32_0;
                                ops::i32_store(vm, 0, l51, 0u32, l41)?;
                                ops::i32_store8(vm, 0, l51, 4u32, l42)?;
                                ops::i32_store8(vm, 0, l51, 5u32, l43)?;
                                ops::i32_store8(vm, 0, l51, 6u32, l44)?;
                                ops::i32_store(vm, 0, l51, 8u32, l46)?;
                                ops::i32_store(vm, 0, l51, 12u32, l48)?;
                                ops::i32_store(vm, 0, l51, 16u32, l49)?;
                                ops::i32_store(vm, 0, l51, 20u32, l50)?;
                                l52 = l51;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l52);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l53 = l4;
                                l54 = 1i32;
                                l55 = 1i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 5u32)?;
                                l56 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                l57 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                l60 = l59;
                                l61 = l5;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l62 = s_i32_0;
                                ops::i32_store(vm, 0, l62, 0u32, l53)?;
                                ops::i32_store8(vm, 0, l62, 4u32, l54)?;
                                ops::i32_store8(vm, 0, l62, 5u32, l55)?;
                                ops::i32_store8(vm, 0, l62, 6u32, l56)?;
                                ops::i32_store(vm, 0, l62, 8u32, l57)?;
                                ops::i32_store(vm, 0, l62, 12u32, l58)?;
                                ops::i32_store(vm, 0, l62, 16u32, l60)?;
                                ops::i32_store(vm, 0, l62, 20u32, l61)?;
                                l63 = l62;
                                vm.set_mapped_i32(g_map, 0usize, l3)?;
                                return Ok(l63);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l38 = ops::i32_add(l38, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l64 = l4;
    l65 = 1i32;
    l66 = 0i32;
    l67 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    l71 = l70;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    l73 = l72;
    l74 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, l64)?;
    ops::i32_store8(vm, 0, l75, 4u32, l65)?;
    ops::i32_store8(vm, 0, l75, 5u32, l66)?;
    ops::i32_store8(vm, 0, l75, 6u32, l67)?;
    ops::i32_store(vm, 0, l75, 8u32, l69)?;
    ops::i32_store(vm, 0, l75, 12u32, l71)?;
    ops::i32_store(vm, 0, l75, 16u32, l73)?;
    ops::i32_store(vm, 0, l75, 20u32, l74)?;
    l76 = l75;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_441339273628(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    l6 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l1, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = l5;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l8)?;
            ops::i32_store8(vm, 0, l13, 4u32, l9)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            l15 = 2i32;
            l16 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 5u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l19 = l5;
                    l20 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l20)?;
                    ops::i32_store(vm, 0, l24, 8u32, l21)?;
                    ops::i32_store(vm, 0, l24, 12u32, l23)?;
                    l25 = l24;
                    l26 = 1i32;
                    l27 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store8(vm, 0, l28, 4u32, l26)?;
                    ops::i32_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l29);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l7, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = l5;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l34)?;
                    ops::i32_store(vm, 0, l36, 12u32, l35)?;
                    l37 = l36;
                    l38 = 2i32;
                    l39 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l37)?;
                    ops::i32_store8(vm, 0, l40, 4u32, l38)?;
                    ops::i32_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l41);
                } else {
                }
            }
            l42 = l5;
            l43 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l42)?;
            ops::i32_store8(vm, 0, l47, 4u32, l43)?;
            ops::i32_store(vm, 0, l47, 8u32, l44)?;
            ops::i32_store(vm, 0, l47, 12u32, l46)?;
            l48 = l47;
            l49 = 1i32;
            l50 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l48)?;
            ops::i32_store8(vm, 0, l51, 4u32, l49)?;
            ops::i32_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, l1, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = l5;
            l55 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l54)?;
            ops::i32_store8(vm, 0, l59, 4u32, l55)?;
            ops::i32_store(vm, 0, l59, 8u32, l57)?;
            ops::i32_store(vm, 0, l59, 12u32, l58)?;
            l60 = l59;
            l61 = 2i32;
            l62 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l60)?;
            ops::i32_store8(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 5u32)?;
    l65 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l65, 0i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l66 = l5;
            l67 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l66)?;
            ops::i32_store8(vm, 0, l72, 4u32, l67)?;
            ops::i32_store(vm, 0, l72, 8u32, l69)?;
            ops::i32_store(vm, 0, l72, 12u32, l71)?;
            l73 = l72;
            l74 = 0i32;
            l75 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, l73)?;
            ops::i32_store8(vm, 0, l76, 4u32, l74)?;
            ops::i32_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l77);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l79 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
    l78 = l79;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l65, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            l78 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l80 = l81;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l65, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
                    l80 = s_i32_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
                    l82 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 4u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l83 = l5;
                            l84 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            l86 = l85;
                            s_i32_0 = ops::i32_load(vm, 0, l82, 8u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store(vm, 0, l88, 0u32, l83)?;
                            ops::i32_store8(vm, 0, l88, 4u32, l84)?;
                            ops::i32_store(vm, 0, l88, 8u32, l86)?;
                            ops::i32_store(vm, 0, l88, 12u32, l87)?;
                            l89 = l88;
                            l90 = 2i32;
                            l91 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, l89)?;
                            ops::i32_store8(vm, 0, l92, 4u32, l90)?;
                            ops::i32_store(vm, 0, l92, 8u32, l91)?;
                            l93 = l92;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l93);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 5u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l94 = l5;
                            l95 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l98, 16u32, 2338321913478411379i64)?;
                            ops::i64_store(vm, 0, l98, 24u32, 2334956331002456429i64)?;
                            ops::i64_store(vm, 0, l98, 32u32, 7152953590211110244i64)?;
                            ops::i32_store8(vm, 0, l98, 40u32, 115i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                            l99 = s_i32_1;
                            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                            ops::i32_store(vm, 0, l99, 4u32, 21i32)?;
                            ops::i32_store(vm, 0, l99, 8u32, 21i32)?;
                            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l99, 16u32, 2338053341507248964i64)?;
                            ops::i64_store(vm, 0, l99, 24u32, 7152953590211112549i64)?;
                            ops::i32_store8(vm, 0, l99, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l99, 33u32, 68i32)?;
                            ops::i32_store8(vm, 0, l99, 34u32, 99i32)?;
                            ops::i32_store8(vm, 0, l99, 35u32, 116i32)?;
                            ops::i32_store8(vm, 0, l99, 36u32, 102i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l98, l99, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l100 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l101 = s_i32_0;
                            ops::i32_store(vm, 0, l101, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l101, 4u32, l95)?;
                            ops::i32_store(vm, 0, l101, 8u32, l97)?;
                            ops::i32_store(vm, 0, l101, 12u32, l100)?;
                            l102 = l101;
                            l103 = 2i32;
                            l104 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, l102)?;
                            ops::i32_store8(vm, 0, l105, 4u32, l103)?;
                            ops::i32_store(vm, 0, l105, 8u32, l104)?;
                            l106 = l105;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l106);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
                    l80 = s_i32_0;
                }
            }
            l107 = 1116333i64;
            l108 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l109 = s_i32_1;
            ops::i64_store(vm, 0, l109, 0u32, l107)?;
            ops::i64_store(vm, 0, l109, 8u32, l108)?;
            l110 = l109;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l111 = s_i32_1;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l111, 16u32, l110)?;
            l112 = 1116304i64;
            l113 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l114 = s_i32_2;
            ops::i64_store(vm, 0, l114, 0u32, l112)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l5, l111, l114, host)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l116 = l5;
                    l117 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                    l119 = l118;
                    s_i32_0 = ops::i32_load(vm, 0, l115, 12u32)?;
                    l120 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l121 = s_i32_0;
                    ops::i32_store(vm, 0, l121, 0u32, l116)?;
                    ops::i32_store8(vm, 0, l121, 4u32, l117)?;
                    ops::i32_store(vm, 0, l121, 8u32, l119)?;
                    ops::i32_store(vm, 0, l121, 12u32, l120)?;
                    l122 = l121;
                    l123 = 2i32;
                    l124 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store(vm, 0, l125, 0u32, l122)?;
                    ops::i32_store8(vm, 0, l125, 4u32, l123)?;
                    ops::i32_store(vm, 0, l125, 8u32, l124)?;
                    l126 = l125;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l126);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
            l127 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
            'blk_12: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_13: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
                            l128 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l129 = l5;
                                    l130 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                    l132 = l131;
                                    s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                                    l133 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l134 = s_i32_0;
                                    ops::i32_store(vm, 0, l134, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l134, 4u32, l130)?;
                                    ops::i32_store(vm, 0, l134, 8u32, l132)?;
                                    ops::i32_store(vm, 0, l134, 12u32, l133)?;
                                    l135 = l134;
                                    l136 = 2i32;
                                    l137 = l6;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l138 = s_i32_0;
                                    ops::i32_store(vm, 0, l138, 0u32, l135)?;
                                    ops::i32_store8(vm, 0, l138, 4u32, l136)?;
                                    ops::i32_store(vm, 0, l138, 8u32, l137)?;
                                    vm.deduct_1(host)?;
                                    l139 = l138;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l139);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l128, 8u32)?;
                            l6 = s_i32_0;
                        } else {
                        }
                    }
                    l140 = 1116333i64;
                    l141 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l142 = s_i32_2;
                    ops::i64_store(vm, 0, l142, 0u32, l140)?;
                    ops::i64_store(vm, 0, l142, 8u32, l141)?;
                    l143 = l142;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l144 = s_i32_2;
                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                    ops::i32_store(vm, 0, l144, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l144, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l144, 16u32, l143)?;
                    l145 = 1116304i64;
                    l146 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l147 = s_i32_3;
                    ops::i64_store(vm, 0, l147, 0u32, l145)?;
                    ops::i64_store(vm, 0, l147, 8u32, l146)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l5, l6, l144, l147, host)?;
                    l148 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l148, 0u32)?;
                    l5 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l148, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l149 = l5;
                            l150 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l151 = s_i32_0;
                            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                            ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                            l152 = l151;
                            s_i32_0 = ops::i32_load(vm, 0, l148, 12u32)?;
                            l153 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l154 = s_i32_0;
                            ops::i32_store(vm, 0, l154, 0u32, l149)?;
                            ops::i32_store8(vm, 0, l154, 4u32, l150)?;
                            ops::i32_store(vm, 0, l154, 8u32, l152)?;
                            ops::i32_store(vm, 0, l154, 12u32, l153)?;
                            l155 = l154;
                            l156 = 2i32;
                            l157 = l6;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l158 = s_i32_0;
                            ops::i32_store(vm, 0, l158, 0u32, l155)?;
                            ops::i32_store8(vm, 0, l158, 4u32, l156)?;
                            ops::i32_store(vm, 0, l158, 8u32, l157)?;
                            l159 = l158;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l159);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l148, 8u32)?;
                    l127 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
            'blk_16: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l160 = l5;
                    l161 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l162 = s_i32_0;
                    ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                    ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                    l163 = l162;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 47i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l164, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l164, 24u32, 5937265352018960485i64)?;
                    ops::i64_store(vm, 0, l164, 32u32, 8382078782883771168i64)?;
                    ops::i32_store8(vm, 0, l164, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l164, 41u32, 103i32)?;
                    ops::i32_store8(vm, 0, l164, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l164, 43u32, 76i32)?;
                    ops::i32_store8(vm, 0, l164, 44u32, 32i32)?;
                    ops::i32_store8(vm, 0, l164, 45u32, 51i32)?;
                    ops::i32_store8(vm, 0, l164, 46u32, 32i32)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                    l165 = s_i32_1;
                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                    ops::i32_store(vm, 0, l165, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l165, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l165, 16u32, 7310593875233369955i64)?;
                    ops::i64_store(vm, 0, l165, 24u32, 7020675452245713010i64)?;
                    ops::i32_store8(vm, 0, l165, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l165, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l165, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l165, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l165, 36u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l164, l165, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    l166 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store(vm, 0, l167, 0u32, l160)?;
                    ops::i32_store8(vm, 0, l167, 4u32, l161)?;
                    ops::i32_store(vm, 0, l167, 8u32, l163)?;
                    ops::i32_store(vm, 0, l167, 12u32, l166)?;
                    l168 = l167;
                    l169 = 2i32;
                    l170 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, l168)?;
                    ops::i32_store8(vm, 0, l171, 4u32, l169)?;
                    ops::i32_store(vm, 0, l171, 8u32, l170)?;
                    l172 = l171;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l172);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l5, l80, l127, l6, host)?;
            l173 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l173, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l173, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l174 = l5;
                    l175 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_0 = ops::i32_load(vm, 0, l173, 8u32)?;
                    l178 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l179 = s_i32_0;
                    ops::i32_store(vm, 0, l179, 0u32, l174)?;
                    ops::i32_store8(vm, 0, l179, 4u32, l175)?;
                    ops::i32_store(vm, 0, l179, 8u32, l177)?;
                    ops::i32_store(vm, 0, l179, 12u32, l178)?;
                    l180 = l179;
                    l181 = 2i32;
                    l182 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l183 = s_i32_0;
                    ops::i32_store(vm, 0, l183, 0u32, l180)?;
                    ops::i32_store8(vm, 0, l183, 4u32, l181)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l183, 8u32, l182)?;
                    l184 = l183;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l184);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l173, 8u32)?;
            l78 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l5, l2, l6, host)?;
    l185 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l185, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l185, 20u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l185, 4u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l186 = l5;
            l187 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l188 = s_i32_0;
            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
            l189 = l188;
            s_i32_0 = ops::i32_load(vm, 0, l185, 16u32)?;
            l190 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l191 = s_i32_0;
            ops::i32_store(vm, 0, l191, 0u32, l186)?;
            ops::i32_store8(vm, 0, l191, 4u32, l187)?;
            ops::i32_store(vm, 0, l191, 8u32, l189)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l191, 12u32, l190)?;
            l192 = l191;
            l193 = 2i32;
            l194 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l195 = s_i32_0;
            ops::i32_store(vm, 0, l195, 0u32, l192)?;
            ops::i32_store8(vm, 0, l195, 4u32, l193)?;
            ops::i32_store(vm, 0, l195, 8u32, l194)?;
            l196 = l195;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l196);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l185, 5u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l197 = l5;
            l198 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
            ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
            l200 = l199;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l201 = s_i32_0;
            ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
            ops::i32_store(vm, 0, l201, 4u32, 28i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l201, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l201, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l201, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l201, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l201, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l201, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l201, 42u32, 111i32)?;
            ops::i32_store8(vm, 0, l201, 43u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
            l202 = s_i32_1;
            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
            ops::i32_store(vm, 0, l202, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l202, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l202, 16u32, 7359007571194307958i64)?;
            ops::i32_store8(vm, 0, l202, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l202, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l202, 26u32, 110i32)?;
            ops::i32_store8(vm, 0, l202, 27u32, 100i32)?;
            ops::i32_store8(vm, 0, l202, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l201, l202, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
            l203 = s_i32_1;
            ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
            ops::i32_store(vm, 0, l203, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l203, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l203, 16u32, 7310595060052029033i64)?;
            ops::i64_store(vm, 0, l203, 24u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l203, 32u32, 8390039475830484595i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l203, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l204 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l205 = s_i32_0;
            ops::i32_store(vm, 0, l205, 0u32, l197)?;
            ops::i32_store8(vm, 0, l205, 4u32, l198)?;
            ops::i32_store(vm, 0, l205, 8u32, l200)?;
            ops::i32_store(vm, 0, l205, 12u32, l204)?;
            l206 = l205;
            l207 = 2i32;
            l208 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l209 = s_i32_0;
            ops::i32_store(vm, 0, l209, 0u32, l206)?;
            ops::i32_store8(vm, 0, l209, 4u32, l207)?;
            ops::i32_store(vm, 0, l209, 8u32, l208)?;
            l210 = l209;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l210);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l5, l78, 0i32, host)?;
    l211 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l211, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l211, 4u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l212 = l5;
            l213 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l214 = s_i32_0;
            ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
            ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
            l215 = l214;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l211, 8u32)?;
            l216 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l217 = s_i32_0;
            ops::i32_store(vm, 0, l217, 0u32, l212)?;
            ops::i32_store8(vm, 0, l217, 4u32, l213)?;
            ops::i32_store(vm, 0, l217, 8u32, l215)?;
            ops::i32_store(vm, 0, l217, 12u32, l216)?;
            l218 = l217;
            l219 = 2i32;
            l220 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l221 = s_i32_0;
            ops::i32_store(vm, 0, l221, 0u32, l218)?;
            ops::i32_store8(vm, 0, l221, 4u32, l219)?;
            ops::i32_store(vm, 0, l221, 8u32, l220)?;
            l222 = l221;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l222);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l211, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l5, s_i32_1, host)?;
    l223 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l223, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l223, 4u32)?;
    'blk_21: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l224 = l5;
            l225 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l226 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
            ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
            l227 = l226;
            s_i32_0 = ops::i32_load(vm, 0, l223, 8u32)?;
            l228 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l229 = s_i32_0;
            ops::i32_store(vm, 0, l229, 0u32, l224)?;
            ops::i32_store8(vm, 0, l229, 4u32, l225)?;
            ops::i32_store(vm, 0, l229, 8u32, l227)?;
            ops::i32_store(vm, 0, l229, 12u32, l228)?;
            l230 = l229;
            l231 = 2i32;
            l232 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l233 = s_i32_0;
            ops::i32_store(vm, 0, l233, 0u32, l230)?;
            ops::i32_store8(vm, 0, l233, 4u32, l231)?;
            ops::i32_store(vm, 0, l233, 8u32, l232)?;
            l234 = l233;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l234);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l185, 6u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l185, 12u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l223, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 20usize, l5, s_i32_1, s_i32_2, host)?;
        } else {
            s_i32_1 = ops::i32_load(vm, 0, l185, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l223, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l5, s_i32_1, s_i32_2, host)?;
        }
    }
    l235 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l235, 4u32)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l236 = l235;
            l237 = 2i32;
            l238 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l239 = s_i32_0;
            ops::i32_store(vm, 0, l239, 0u32, l236)?;
            ops::i32_store8(vm, 0, l239, 4u32, l237)?;
            ops::i32_store(vm, 0, l239, 8u32, l238)?;
            l240 = l239;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l240);
        } else {
        }
    }
    l241 = l235;
    l242 = 1i32;
    l243 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l244 = s_i32_0;
    ops::i32_store(vm, 0, l244, 0u32, l241)?;
    ops::i32_store8(vm, 0, l244, 4u32, l242)?;
    ops::i32_store(vm, 0, l244, 8u32, l243)?;
    l245 = l244;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l245);
    }

    #[inline(never)]
    pub fn f_a90e88f74d5a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l3 = 1116039i64;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 1114760i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = 1116040i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l6)?;
            ops::i32_store(vm, 0, l15, 20u32, l10)?;
            ops::i32_store(vm, 0, l15, 24u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 96i64, host)?;
    l17 = s_i32_0;
    l18 = 1116039i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l20, host)?;
    l21 = 1114671i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l23, host)?;
    l24 = 1114376i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l26, host)?;
    l27 = 1114387i64;
    l28 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l29 = s_i32_1;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l29, host)?;
    l30 = 1114626i64;
    l31 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l32 = s_i32_1;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l32, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l33 = s_i32_1;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l33, 16u32, 8462087105527701343i64)?;
    ops::i32_store8(vm, 0, l33, 24u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l33, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l34 = 1114424i64;
    l35 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l36 = s_i32_1;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l36, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l37 = 1114627i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l39, host)?;
    l40 = 1114626i64;
    l41 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l42 = s_i32_1;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l42, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l43 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l43, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l44 = 1114424i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l46, host)?;
    l47 = 1114372i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l49, host)?;
    l50 = 1114374i64;
    l51 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l52 = s_i32_1;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l52, host)?;
    l53 = 1114392i64;
    l54 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l55 = s_i32_1;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l55, host)?;
    l56 = 2228432i64;
    l57 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l58 = s_i32_1;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l58, host)?;
    l59 = 1114375i64;
    l60 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l61 = s_i32_1;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l61, host)?;
    l62 = 1114824i64;
    l63 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l64 = s_i32_1;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l64, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 8i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l65 = 1114824i64;
    l66 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l67 = s_i32_1;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l67, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 32i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l68 = 1114813i64;
    l69 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l70 = s_i32_1;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l70, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 2i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l71 = 1114824i64;
    l72 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l73, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 12i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l74 = 1114824i64;
    l75 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l76 = s_i32_1;
    ops::i64_store(vm, 0, l76, 0u32, l74)?;
    ops::i64_store(vm, 0, l76, 8u32, l75)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l76, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(s_i32_1), host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l77 = 1114813i64;
    l78 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l79 = s_i32_1;
    ops::i64_store(vm, 0, l79, 0u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l79, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 2i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l80 = 1114824i64;
    l81 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l82 = s_i32_1;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l82, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, s_i32_1, host)?;
    l83 = 1114373i64;
    l84 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l85 = s_i32_1;
    ops::i64_store(vm, 0, l85, 0u32, l83)?;
    ops::i64_store(vm, 0, l85, 8u32, l84)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l85, host)?;
    l86 = 1114627i64;
    l87 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l88 = s_i32_1;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l88, host)?;
    l89 = 1114672i64;
    l90 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l91 = s_i32_1;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l91, host)?;
    l92 = 1116040i64;
    l93 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l94 = s_i32_1;
    ops::i64_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l17, l94, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l17, host)?;
    l95 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_3d61c6619e82_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l149: i64 = 0i64;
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
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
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
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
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
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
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
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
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
    l149 = 1116050i64;
    l150 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l151 = s_i32_2;
    ops::i64_store(vm, 0, l151, 0u32, l149)?;
    ops::i64_store(vm, 0, l151, 8u32, l150)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l151, host)?;
    l152 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l152, 4u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l153 = l6;
            l154 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l155 = s_i32_0;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            l156 = l155;
            l157 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l152, 8u32)?;
            l158 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l159 = s_i32_0;
            ops::i32_store(vm, 0, l159, 0u32, l153)?;
            ops::i32_store8(vm, 0, l159, 4u32, l154)?;
            ops::i32_store(vm, 0, l159, 8u32, l156)?;
            ops::i64_store(vm, 0, l159, 16u32, l157)?;
            ops::i32_store(vm, 0, l159, 24u32, l158)?;
            l160 = l159;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l160));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l152, 5u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l161 = l6;
            l162 = l1;
            l163 = l2;
            l164 = l7;
            l165 = l3;
            l166 = l4;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            vm.deduct_1(host)?;
            let __t12 = l161;
            let __t13 = l162;
            let __t14 = l163;
            let __t15 = l164;
            let __t16 = l165;
            let __t17 = l166;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 12usize, __t12, __t13, __t14, __t15, __t16, __t17);
        } else {
        }
    }
    l167 = 1116720i64;
    l168 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l169 = s_i32_2;
    ops::i64_store(vm, 0, l169, 0u32, l167)?;
    ops::i64_store(vm, 0, l169, 8u32, l168)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, l20, l169, host)?;
    l170 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l170, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l170, 4u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l171 = l6;
            l172 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l173 = s_i32_0;
            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
            l174 = l173;
            l175 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l170, 8u32)?;
            l176 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l177 = s_i32_0;
            ops::i32_store(vm, 0, l177, 0u32, l171)?;
            ops::i32_store8(vm, 0, l177, 4u32, l172)?;
            ops::i32_store(vm, 0, l177, 8u32, l174)?;
            ops::i64_store(vm, 0, l177, 16u32, l175)?;
            ops::i32_store(vm, 0, l177, 24u32, l176)?;
            l178 = l177;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l178));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l170, 5u32)?;
    'blk_21: {
        if s_i32_0 != 0 {
            l179 = l6;
            l180 = l1;
            l181 = l2;
            l182 = l7;
            l183 = l3;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t18 = l179;
            let __t19 = l180;
            let __t20 = l181;
            let __t21 = l182;
            let __t22 = l183;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_ret_i32(c_map, 13usize, __t18, __t19, __t20, __t21, __t22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l20, host)?;
    'blk_22: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l184 = 1116039i64;
            l185 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l186 = s_i32_2;
            ops::i64_store(vm, 0, l186, 0u32, l184)?;
            ops::i64_store(vm, 0, l186, 8u32, l185)?;
            l187 = 1116040i64;
            l188 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l189 = s_i32_3;
            ops::i64_store(vm, 0, l189, 0u32, l187)?;
            ops::i64_store(vm, 0, l189, 8u32, l188)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 15usize, l1, l7, l186, l189, host)?;
            l190 = s_i64_0;
            l191 = l1;
            l192 = l7;
            l193 = l190;
            'blk_23: {
                if ops::i64_le_u(l192, l193) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l191, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l193, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_24: {
                if s_i32_0 != 0 {
                    l194 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l191, l192, l193, host)?;
                    l195 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l196 = s_i32_0;
                    ops::i32_store8(vm, 0, l196, 0u32, l194)?;
                    ops::i32_store(vm, 0, l196, 4u32, l195)?;
                    s_i32_0 = l196;
                } else {
                    l197 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l198 = s_i32_0;
                    ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                    ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                    l199 = l198;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l200 = s_i32_0;
                    ops::i32_store8(vm, 0, l200, 0u32, l197)?;
                    ops::i32_store(vm, 0, l200, 4u32, l199)?;
                    s_i32_0 = l200;
                }
            }
            l201 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l201, 0u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l201, 4u32)?;
                    l202 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l203 = s_i32_2;
                    ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                    ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l6, l202, l203, host)?;
                    l204 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l204, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l204, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l205 = l6;
                            l206 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l207 = s_i32_0;
                            ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
                            ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
                            l208 = l207;
                            l209 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l204, 8u32)?;
                            l210 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l211 = s_i32_0;
                            ops::i32_store(vm, 0, l211, 0u32, l205)?;
                            ops::i32_store8(vm, 0, l211, 4u32, l206)?;
                            ops::i32_store(vm, 0, l211, 8u32, l208)?;
                            ops::i64_store(vm, 0, l211, 16u32, l209)?;
                            ops::i32_store(vm, 0, l211, 24u32, l210)?;
                            l212 = l211;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l212));
                        } else {
                        }
                    }
                    l213 = l6;
                    l214 = 1i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l204, 8u32)?;
                    l215 = s_i32_0;
                    l216 = l190;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l217 = s_i32_0;
                    ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
                    ops::i32_store(vm, 0, l217, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l217, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
                    l218 = l217;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l219 = s_i32_0;
                    ops::i32_store(vm, 0, l219, 0u32, l213)?;
                    ops::i32_store8(vm, 0, l219, 4u32, l214)?;
                    ops::i32_store(vm, 0, l219, 8u32, l215)?;
                    ops::i64_store(vm, 0, l219, 16u32, l216)?;
                    ops::i32_store(vm, 0, l219, 24u32, l218)?;
                    l220 = l219;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l220));
                } else {
                }
            }
        } else {
        }
    }
    l221 = l6;
    l222 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l223 = s_i32_0;
    ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
    ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
    l224 = l223;
    l225 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l226 = s_i32_0;
    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
    ops::i32_store(vm, 0, l226, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l226, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l226, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l226, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l226, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l226, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l226, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l226, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l226, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l226, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l226, host)?;
    l227 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l228 = s_i32_0;
    ops::i32_store(vm, 0, l228, 0u32, l221)?;
    ops::i32_store8(vm, 0, l228, 4u32, l222)?;
    ops::i32_store(vm, 0, l228, 8u32, l224)?;
    ops::i64_store(vm, 0, l228, 16u32, l225)?;
    ops::i32_store(vm, 0, l228, 24u32, l227)?;
    vm.deduct_1(host)?;
    l229 = l228;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l229));
    }

    #[inline(never)]
    pub fn f_3d61c6619e82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3d61c6619e82_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e677dd599593(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114652i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    l8 = 1114388i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1114509i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    l16 = 1114673i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    l20 = 1116050i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    l24 = 1116720i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 16u32, l7)?;
    ops::i32_store(vm, 0, l28, 20u32, l11)?;
    ops::i32_store(vm, 0, l28, 24u32, l15)?;
    ops::i32_store(vm, 0, l28, 28u32, l19)?;
    ops::i32_store(vm, 0, l28, 32u32, l23)?;
    ops::i32_store(vm, 0, l28, 36u32, l27)?;
    l29 = l28;
    l30 = l29;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l32 = s_i32_0;
    l33 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l33, l32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
            l34 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l34, host)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l35, 5u32)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l36 = l35;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l36);
                    } else {
                    }
                }
            }
            l33 = ops::i32_add(l33, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l37 = l3;
    l38 = 1i32;
    l39 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l37)?;
    ops::i32_store8(vm, 0, l42, 4u32, l38)?;
    ops::i32_store8(vm, 0, l42, 5u32, l39)?;
    ops::i32_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_d26a3a6d58d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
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
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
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
    let mut l96: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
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
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
    l6 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = l5;
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 58i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 8171062582550548591i64)?;
            ops::i64_store(vm, 0, l14, 32u32, 2333181761949952373i64)?;
            ops::i64_store(vm, 0, l14, 40u32, 7308251910953001334i64)?;
            ops::i64_store(vm, 0, l14, 48u32, 8096100383734719585i64)?;
            ops::i32_store8(vm, 0, l14, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l14, 57u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 8100131176265901151i64)?;
            ops::i32_store8(vm, 0, l15, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 25u32, 105i32)?;
            ops::i32_store8(vm, 0, l15, 26u32, 111i32)?;
            ops::i32_store8(vm, 0, l15, 27u32, 110i32)?;
            ops::i32_store8(vm, 0, l15, 28u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l7)?;
            ops::i32_store8(vm, 0, l17, 4u32, l8)?;
            ops::i32_store(vm, 0, l17, 8u32, l12)?;
            ops::i64_store(vm, 0, l17, 16u32, l13)?;
            ops::i32_store(vm, 0, l17, 24u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = 1114112i64;
    l20 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_2;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l1, l6, l21, host)?;
    l22 = s_i32_0;
    l23 = 1114753i64;
    l24 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_2;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l22, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l27 = l5;
            l28 = 0i32;
            l29 = 0i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            l33 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l27)?;
            ops::i32_store8(vm, 0, l35, 4u32, l28)?;
            ops::i32_store(vm, 0, l35, 8u32, l32)?;
            ops::i64_store(vm, 0, l35, 16u32, l33)?;
            ops::i32_store(vm, 0, l35, 24u32, l34)?;
            l36 = l35;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l36);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l37 = l5;
            l38 = 0i32;
            l39 = 0i64;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            l43 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 57i32, host)?;
            vm.deduct_1(host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l44, 24u32, 2319692690148770848i64)?;
            ops::i64_store(vm, 0, l44, 32u32, 8390876208520262753i64)?;
            ops::i64_store(vm, 0, l44, 40u32, 7956013753414610720i64)?;
            ops::i64_store(vm, 0, l44, 48u32, 8100131176265901151i64)?;
            ops::i32_store8(vm, 0, l44, 56u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l45, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l45, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l45, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l45, 19u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l44, l45, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l37)?;
            ops::i32_store8(vm, 0, l47, 4u32, l38)?;
            ops::i32_store(vm, 0, l47, 8u32, l42)?;
            ops::i64_store(vm, 0, l47, 16u32, l43)?;
            ops::i32_store(vm, 0, l47, 24u32, l46)?;
            l48 = l47;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l48);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
    l49 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l50 = l5;
            l51 = 0i32;
            l52 = 0i64;
            l53 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            l56 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 56i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l57, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l57, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l57, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l57, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l57, 48u32, 8387498147775930738i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l58 = s_i32_1;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l58, 16u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l58, 24u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l57, l58, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l59 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l50)?;
            ops::i32_store8(vm, 0, l60, 4u32, l51)?;
            ops::i32_store(vm, 0, l60, 8u32, l55)?;
            ops::i64_store(vm, 0, l60, 16u32, l56)?;
            ops::i32_store(vm, 0, l60, 24u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l61);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), l49), 1i64), host)?;
    l62 = s_i32_0;
    vm.deduct_1(host)?;
    l63 = 1114753i64;
    l64 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l65 = s_i32_1;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l62, l65, host)?;
    l66 = l1;
    l67 = l49;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l68 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        if ops::i64_le_u(l67, l68) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
            s_i32_0 = ops::i64_le_u(l68, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l69 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l66, l67, l68, host)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l69)?;
            ops::i32_store(vm, 0, l71, 4u32, l70)?;
            s_i32_0 = l71;
        } else {
            l72 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l72)?;
            ops::i32_store(vm, 0, l75, 4u32, l74)?;
            s_i32_0 = l75;
        }
    }
    l76 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
            l77 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l62, l77, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l62, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
    'blk_8: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
            l79 = s_i32_0;
            l80 = l5;
            l81 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l82 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l79, 8u32)?;
            l83 = ops::i64_add(l49, ops::i64_sub(s_i64_1, 1i64));
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            l85 = l84;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l82)?;
            ops::i64_store(vm, 0, l86, 16u32, l83)?;
            ops::i32_store(vm, 0, l86, 24u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l87);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
                    l88 = s_i32_0;
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 13usize, l5, l1, l49, l3, 0i32, host)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 4u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l90 = l5;
            l91 = 0i32;
            l92 = 0i64;
            l93 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            l95 = l94;
            l96 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l89, 24u32)?;
            l97 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, l90)?;
            ops::i32_store8(vm, 0, l98, 4u32, l91)?;
            ops::i32_store(vm, 0, l98, 8u32, l95)?;
            ops::i64_store(vm, 0, l98, 16u32, l96)?;
            ops::i32_store(vm, 0, l98, 24u32, l97)?;
            l99 = l98;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l99);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l89, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l100 = s_i32_0;
    l101 = 1114753i64;
    l102 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l103 = s_i32_1;
    ops::i64_store(vm, 0, l103, 0u32, l101)?;
    ops::i64_store(vm, 0, l103, 8u32, l102)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l100, l103, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l89, 8u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l100, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l100, host)?;
    l104 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l104, 0i64, host)?;
    l105 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
    'blk_11: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
            l106 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l106, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l104, 4u32)?;
            'blk_12: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    vm.deduct_1(host)?;
                    l107 = l5;
                    l108 = 0i32;
                    l109 = 0i64;
                    l110 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l111 = s_i32_0;
                    ops::i64_store(vm, 0, l111, 0u32, l109)?;
                    ops::i64_store(vm, 0, l111, 8u32, l110)?;
                    l112 = l111;
                    l113 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                    ops::i32_store(vm, 0, l114, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l114, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l114, 16u32, 7310575252086552133i64)?;
                    ops::i64_store(vm, 0, l114, 24u32, 3545518319379685476i64)?;
                    ops::i64_store(vm, 0, l114, 32u32, 8315162648046563360i64)?;
                    ops::i64_store(vm, 0, l114, 40u32, 7957695015410037347i64)?;
                    ops::i32_store8(vm, 0, l114, 48u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l115 = s_i32_1;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l115, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l115, 16u32, 2334379873393669485i64)?;
                    ops::i64_store(vm, 0, l115, 24u32, 7306087014282391151i64)?;
                    ops::i32_store8(vm, 0, l115, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l115, 33u32, 73i32)?;
                    ops::i32_store8(vm, 0, l115, 34u32, 68i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l114, l115, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l116 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l117 = s_i32_0;
                    ops::i32_store(vm, 0, l117, 0u32, l107)?;
                    ops::i32_store8(vm, 0, l117, 4u32, l108)?;
                    ops::i32_store(vm, 0, l117, 8u32, l112)?;
                    ops::i64_store(vm, 0, l117, 16u32, l113)?;
                    ops::i32_store(vm, 0, l117, 24u32, l116)?;
                    l118 = l117;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l118);
                } else {
                }
            }
            vm.deduct_1(host)?;
            l119 = l5;
            l120 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l106, 0u32)?;
            l121 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l89, 16u32)?;
            l122 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l123 = s_i32_0;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            l124 = l123;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, l119)?;
            ops::i32_store8(vm, 0, l125, 4u32, l120)?;
            ops::i32_store(vm, 0, l125, 8u32, l121)?;
            ops::i64_store(vm, 0, l125, 16u32, l122)?;
            ops::i32_store(vm, 0, l125, 24u32, l124)?;
            s_i32_0 = l125;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l126 = l5;
                    l127 = 0i32;
                    l128 = 0i64;
                    vm.deduct_1(host)?;
                    l129 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l130 = s_i32_0;
                    ops::i64_store(vm, 0, l130, 0u32, l128)?;
                    ops::i64_store(vm, 0, l130, 8u32, l129)?;
                    l131 = l130;
                    l132 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 56i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                    ops::i32_store(vm, 0, l133, 4u32, 40i32)?;
                    ops::i32_store(vm, 0, l133, 8u32, 40i32)?;
                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l133, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l133, 24u32, 7310575252086552165i64)?;
                    ops::i64_store(vm, 0, l133, 32u32, 3545518319379685476i64)?;
                    ops::i64_store(vm, 0, l133, 40u32, 8315162648046563360i64)?;
                    ops::i64_store(vm, 0, l133, 48u32, 7957695015410037347i64)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l133, host)?;
                    l134 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, l126)?;
                    ops::i32_store8(vm, 0, l135, 4u32, l127)?;
                    ops::i32_store(vm, 0, l135, 8u32, l131)?;
                    ops::i64_store(vm, 0, l135, 16u32, l132)?;
                    ops::i32_store(vm, 0, l135, 24u32, l134)?;
                    s_i32_0 = l135;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l105, 8u32)?;
                    l136 = s_i32_0;
                    l137 = l5;
                    vm.deduct_1(host)?;
                    l138 = 0i32;
                    l139 = 0i64;
                    l140 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l141 = s_i32_0;
                    ops::i64_store(vm, 0, l141, 0u32, l139)?;
                    ops::i64_store(vm, 0, l141, 8u32, l140)?;
                    l142 = l141;
                    l143 = l2;
                    l144 = l136;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store(vm, 0, l145, 0u32, l137)?;
                    ops::i32_store8(vm, 0, l145, 4u32, l138)?;
                    ops::i32_store(vm, 0, l145, 8u32, l142)?;
                    ops::i64_store(vm, 0, l145, 16u32, l143)?;
                    ops::i32_store(vm, 0, l145, 24u32, l144)?;
                    s_i32_0 = l145;
                }
            }
        }
    }
    l146 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_c1c774485eff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l52: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_2;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l3, l9, host)?;
    l10 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, ops::i64_add(l3, 1i64), host)?;
    l11 = s_i64_0;
    l12 = 0i32;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l13 = 1114112i64;
            l14 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_3;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l11, l15, host)?;
            l16 = 1114370i64;
            l17 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_2;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l6, s_i32_1, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l20 = l6;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    l24 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, l20)?;
                    ops::i32_store8(vm, 0, l26, 4u32, l21)?;
                    ops::i32_store(vm, 0, l26, 8u32, l23)?;
                    ops::i64_store(vm, 0, l26, 16u32, l24)?;
                    ops::i32_store(vm, 0, l26, 24u32, l25)?;
                    l27 = l26;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 5u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, ops::i64_add(l11, 1i64), host)?;
                    l11 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l6, l1, l11, l4, 1i32, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l29);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l28, 16u32)?;
    l30 = s_i64_0;
    'blk_5: {
        if l12 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, l30, host)?;
            l30 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l31 = l6;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    l35 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l36, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l36, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l36, 40u32, 7311152469229203049i64)?;
                    ops::i32_store8(vm, 0, l36, 48u32, 114i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 7956016060667479156i64)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l37, 24u32, 103i32)?;
                    ops::i32_store8(vm, 0, l37, 25u32, 84i32)?;
                    ops::i32_store8(vm, 0, l37, 26u32, 111i32)?;
                    ops::i32_store8(vm, 0, l37, 27u32, 87i32)?;
                    ops::i32_store8(vm, 0, l37, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l37, 29u32, 115i32)?;
                    ops::i32_store8(vm, 0, l37, 30u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l36, l37, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l32)?;
                    ops::i32_store(vm, 0, l39, 8u32, l34)?;
                    ops::i64_store(vm, 0, l39, 16u32, l35)?;
                    ops::i32_store(vm, 0, l39, 24u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l40);
                } else {
                }
            }
            l41 = 1114112i64;
            l42 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_3;
            ops::i64_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l30, l43, host)?;
            l44 = 1114371i64;
            l45 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_2;
            ops::i64_store(vm, 0, l46, 0u32, l44)?;
            ops::i64_store(vm, 0, l46, 8u32, l45)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l6, s_i32_1, l46, host)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l48 = l6;
                    l49 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    l52 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l48)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l49)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l54, 8u32, l51)?;
                    ops::i64_store(vm, 0, l54, 16u32, l52)?;
                    ops::i32_store(vm, 0, l54, 24u32, l53)?;
                    l55 = l54;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 5u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = l6;
                    l57 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    l60 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l61, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 2321945572294214688i64)?;
                    ops::i64_store(vm, 0, l61, 32u32, 2334956331002195043i64)?;
                    ops::i64_store(vm, 0, l61, 40u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l61, 48u32, 114i32)?;
                    ops::i32_store8(vm, 0, l61, 49u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                    l62 = s_i32_1;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 7311152469229203049i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 7598263422823986290i64)?;
                    ops::i64_store(vm, 0, l62, 32u32, 7886754400613721966i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l61, l62, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l56)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l57)?;
                    ops::i32_store(vm, 0, l64, 8u32, l59)?;
                    ops::i64_store(vm, 0, l64, 16u32, l60)?;
                    ops::i32_store(vm, 0, l64, 24u32, l63)?;
                    l65 = l64;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l65);
                } else {
                }
            }
            l30 = ops::i64_add(l30, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l66 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l66, l10, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l28, 8u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l66, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l66, host)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 12u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, l6, l67, host)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 8u32)?;
            vm.deduct_1(host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l70 = l6;
                            l71 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                            l73 = l72;
                            l74 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                            l75 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store(vm, 0, l76, 0u32, l70)?;
                            ops::i32_store8(vm, 0, l76, 4u32, l71)?;
                            ops::i32_store(vm, 0, l76, 8u32, l73)?;
                            ops::i64_store(vm, 0, l76, 16u32, l74)?;
                            ops::i32_store(vm, 0, l76, 24u32, l75)?;
                            l77 = l76;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(l77);
                        } else {
                        }
                    }
                    l78 = l6;
                    l79 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                    l80 = s_i32_0;
                    l81 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l78)?;
                    ops::i32_store8(vm, 0, l84, 4u32, l79)?;
                    ops::i32_store(vm, 0, l84, 8u32, l80)?;
                    ops::i64_store(vm, 0, l84, 16u32, l81)?;
                    ops::i32_store(vm, 0, l84, 24u32, l83)?;
                    l85 = l84;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l85);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l6, l67, host)?;
    l86 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
    vm.deduct_1(host)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l87 = l6;
            l88 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            l91 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, l87)?;
            ops::i32_store8(vm, 0, l93, 4u32, l88)?;
            ops::i32_store(vm, 0, l93, 8u32, l90)?;
            ops::i64_store(vm, 0, l93, 16u32, l91)?;
            ops::i32_store(vm, 0, l93, 24u32, l92)?;
            l94 = l93;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l94);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l86, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l6, s_i32_1, host)?;
    l95 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l96 = l6;
            l97 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            l100 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
            l101 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l96)?;
            ops::i32_store8(vm, 0, l102, 4u32, l97)?;
            ops::i32_store(vm, 0, l102, 8u32, l99)?;
            ops::i64_store(vm, 0, l102, 16u32, l100)?;
            ops::i32_store(vm, 0, l102, 24u32, l101)?;
            l103 = l102;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l103);
        } else {
        }
    }
    l104 = l6;
    l105 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
    l106 = s_i32_0;
    l107 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l108 = s_i32_0;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    l109 = l108;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, l104)?;
    ops::i32_store8(vm, 0, l110, 4u32, l105)?;
    ops::i32_store(vm, 0, l110, 8u32, l106)?;
    ops::i64_store(vm, 0, l110, 16u32, l107)?;
    ops::i32_store(vm, 0, l110, 24u32, l109)?;
    l111 = l110;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l111);
    }

    #[inline(never)]
    pub fn f_d32d77aaaf2d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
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
    let mut l64: i64 = 0i64;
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
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 1usize, l7, l1, ops::i64_add(l3, 1i64), l4, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l7;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l9)?;
            ops::i32_store8(vm, 0, l15, 4u32, l10)?;
            ops::i32_store(vm, 0, l15, 8u32, l12)?;
            ops::i64_store(vm, 0, l15, 16u32, l13)?;
            ops::i32_store(vm, 0, l15, 24u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l8, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, s_i32_1, host)?;
    l17 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l17, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l7;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            l22 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l18)?;
            ops::i32_store8(vm, 0, l24, 4u32, l19)?;
            ops::i32_store(vm, 0, l24, 8u32, l21)?;
            ops::i64_store(vm, 0, l24, 16u32, l22)?;
            ops::i32_store(vm, 0, l24, 24u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l26 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l8, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l1, s_i64_1, host)?;
    l27 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l27, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l28 = l7;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 2338328219547684975i64)?;
            ops::i64_store(vm, 0, l33, 32u32, 2334956331002456429i64)?;
            ops::i64_store(vm, 0, l33, 40u32, 7454127484640130153i64)?;
            ops::i32_store8(vm, 0, l33, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 49u32, 116i32)?;
            ops::i32_store8(vm, 0, l33, 50u32, 32i32)?;
            ops::i32_store8(vm, 0, l33, 51u32, 40i32)?;
            ops::i32_store8(vm, 0, l33, 52u32, 91i32)?;
            ops::i32_store8(vm, 0, l33, 53u32, 118i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 2340781491832056929i64)?;
            ops::i64_store(vm, 0, l34, 24u32, 7161954231051903323i64)?;
            ops::i64_store(vm, 0, l34, 32u32, 7021786302599145821i64)?;
            ops::i32_store8(vm, 0, l34, 40u32, 110i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l34, 41u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l28)?;
            ops::i32_store8(vm, 0, l36, 4u32, l29)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i64_store(vm, 0, l36, 16u32, l32)?;
            ops::i32_store(vm, 0, l36, 24u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l26, l1, l27, l4, l5, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = l38;
            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l41 = s_i32_0;
            vm.memory_copy(0, 0, l41, l39, 28i32, host)?;
            ops::i32_store(vm, 0, l41, 0u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 24u32)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l44, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l44, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l44, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l44, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l44, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l44, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l44, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l44, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l44, host)?;
    l45 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l43, l45, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l46 = s_i32_0;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = l2;
            l51 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l46)?;
            ops::i32_store8(vm, 0, l52, 4u32, l47)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l52, 8u32, l49)?;
            ops::i64_store(vm, 0, l52, 16u32, l50)?;
            ops::i32_store(vm, 0, l52, 24u32, l51)?;
            l53 = l52;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l53);
        } else {
        }
    }
    l54 = 1114112i64;
    l55 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l56 = s_i32_2;
    ops::i64_store(vm, 0, l56, 0u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l1, l27, l56, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l57, host)?;
    l58 = s_i32_0;
    'blk_6: {
        if ops::i32_eq(l58, 255i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l58, 2239i32);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_4 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 12usize, l26, l1, l58, l27, ops::i64_extend_i32_u(s_i32_4), l4, host)?;
            l59 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
                    l60 = s_i32_0;
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    l64 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 24u32)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, l60)?;
                    ops::i32_store8(vm, 0, l66, 4u32, l61)?;
                    ops::i32_store(vm, 0, l66, 8u32, l63)?;
                    ops::i64_store(vm, 0, l66, 16u32, l64)?;
                    ops::i32_store(vm, 0, l66, 24u32, l65)?;
                    l67 = l66;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l67);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
            l68 = s_i32_0;
            l69 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
            l70 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l59, 16u32)?;
            l71 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l68)?;
            ops::i32_store8(vm, 0, l74, 4u32, l69)?;
            ops::i32_store(vm, 0, l74, 8u32, l70)?;
            ops::i64_store(vm, 0, l74, 16u32, l71)?;
            ops::i32_store(vm, 0, l74, 24u32, l73)?;
            l75 = l74;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l75);
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l76 = s_i32_2;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_3;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l26, l57, l76, l77, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l80 = s_i32_0;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            l84 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l83)?;
            ops::i64_store(vm, 0, l86, 16u32, l84)?;
            ops::i32_store(vm, 0, l86, 24u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l88 = l1;
            l89 = l27;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l90 = ops::i64_extend_i32_u(s_i32_0);
            'blk_11: {
                if ops::i64_le_u(l89, l90) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l88, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l90, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l91 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l88, l89, l90, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l91)?;
                    ops::i32_store(vm, 0, l93, 4u32, l92)?;
                    s_i32_0 = l93;
                } else {
                    l94 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    l96 = l95;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store8(vm, 0, l97, 0u32, l94)?;
                    ops::i32_store(vm, 0, l97, 4u32, l96)?;
                    s_i32_0 = l97;
                }
            }
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                    l99 = s_i32_0;
                    s_i32_0 = l99;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    s_i32_0 = l100;
                }
            }
            l101 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l26, s_i32_1, l101, host)?;
            l102 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 4u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
                    l103 = s_i32_0;
                    l104 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    l107 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
                    l108 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l109 = s_i32_0;
                    ops::i32_store(vm, 0, l109, 0u32, l103)?;
                    ops::i32_store8(vm, 0, l109, 4u32, l104)?;
                    ops::i32_store(vm, 0, l109, 8u32, l106)?;
                    ops::i64_store(vm, 0, l109, 16u32, l107)?;
                    ops::i32_store(vm, 0, l109, 24u32, l108)?;
                    l110 = l109;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l110);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l111 = s_i32_0;
            l112 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l114 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            l116 = l115;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, l111)?;
            ops::i32_store8(vm, 0, l117, 4u32, l112)?;
            ops::i32_store(vm, 0, l117, 8u32, l113)?;
            ops::i64_store(vm, 0, l117, 16u32, l114)?;
            ops::i32_store(vm, 0, l117, 24u32, l116)?;
            l118 = l117;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l118);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_eq(l58, 203i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l58, 616i32);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
            l119 = s_i32_0;
            l120 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            l123 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l124, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l124, 24u32, 8241996475704889455i64)?;
            ops::i64_store(vm, 0, l124, 32u32, 8243118315559740775i64)?;
            ops::i64_store(vm, 0, l124, 40u32, 2334106385645858401i64)?;
            ops::i32_store8(vm, 0, l124, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l124, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l124, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l124, 51u32, 32i32)?;
            ops::i32_store8(vm, 0, l124, 52u32, 109i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l125 = s_i32_1;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l125, 16u32, 7022900863679296609i64)?;
            ops::i64_store(vm, 0, l125, 24u32, 2338053341355275628i64)?;
            ops::i64_store(vm, 0, l125, 32u32, 7161954231051903323i64)?;
            ops::i32_store8(vm, 0, l125, 40u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l124, l125, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l126 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, l119)?;
            ops::i32_store8(vm, 0, l127, 4u32, l120)?;
            ops::i32_store(vm, 0, l127, 8u32, l122)?;
            ops::i64_store(vm, 0, l127, 16u32, l123)?;
            ops::i32_store(vm, 0, l127, 24u32, l126)?;
            l128 = l127;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l128);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l26, host)?;
    l129 = s_i32_0;
    l130 = 1i32;
    l131 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l132, 16u32, l131)?;
    l133 = l132;
    l134 = ops::i64_add(l27, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    l136 = l135;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, l129)?;
    ops::i32_store8(vm, 0, l137, 4u32, l130)?;
    ops::i32_store(vm, 0, l137, 8u32, l133)?;
    ops::i64_store(vm, 0, l137, 16u32, l134)?;
    ops::i32_store(vm, 0, l137, 24u32, l136)?;
    l138 = l137;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l138);
    }

    #[inline(never)]
    pub fn f_7eacdc5611e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l88: i64 = 0i64;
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
    let mut l166: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, 0i64, l6, host)?;
    l7 = s_i32_0;
    l8 = 1116039i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l10, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l3;
            l12 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l11;
            let __t1 = l12;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l14 = l3;
                    l15 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store8(vm, 0, l17, 4u32, l15)?;
                    ops::i32_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l19 = l3;
                    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
                    l20 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    let __t2 = l19;
                    let __t3 = l20;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t2, __t3);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l7, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = l3;
            l23 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l22)?;
            ops::i32_store8(vm, 0, l25, 4u32, l23)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
    l27 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l27, s_i32_1, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l28 = l3;
            l29 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t4 = l28;
            let __t5 = l29;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t4, __t5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l31 = l3;
            l32 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l31)?;
            ops::i32_store8(vm, 0, l34, 4u32, l32)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_9: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l36 = l3;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l38, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l38, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l38, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l38, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l38, 48u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 14i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l39, 16u32, 8390326387112570734i64)?;
            ops::i32_store8(vm, 0, l39, 24u32, 121i32)?;
            ops::i32_store8(vm, 0, l39, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l39, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l39, 27u32, 121i32)?;
            ops::i32_store8(vm, 0, l39, 28u32, 115i32)?;
            ops::i32_store8(vm, 0, l39, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l38, l39, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 7525622121320443237i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 8027793262296068896i64)?;
            ops::i32_store8(vm, 0, l40, 32u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l40, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l36)?;
            ops::i32_store8(vm, 0, l42, 4u32, l37)?;
            ops::i32_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l44 = l45;
    l46 = 1116304i64;
    l47 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_1;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l27, l48, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, l1, l44, host)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l50 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
        } else {
        }
    }
    l51 = 1116333i64;
    vm.deduct_1(host)?;
    l52 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_1;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l27, l53, host)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = 0i32;
            l55 = l27;
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l57 = s_i32_0;
            l58 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l58, l57) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
                    l59 = s_i32_0;
                    'blk_14: {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l59, s_i32_1, host)?;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                l54 = 1i32;
                            } else {
                            }
                        }
                    }
                    l58 = ops::i32_add(l58, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            'blk_16: {
                if l54 != 0 {
                    l60 = 1116039i64;
                    l61 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_2;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l3, l27, l62, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l64 = l3;
                            l65 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                            l66 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, l64)?;
                            ops::i32_store8(vm, 0, l67, 4u32, l65)?;
                            ops::i32_store(vm, 0, l67, 8u32, l66)?;
                            l68 = l67;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l68));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                    'blk_18: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l3, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 4u32)?;
                            'blk_19: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l71 = l3;
                                    l72 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l70, 12u32)?;
                                    l73 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, l71)?;
                                    ops::i32_store8(vm, 0, l74, 4u32, l72)?;
                                    ops::i32_store(vm, 0, l74, 8u32, l73)?;
                                    l75 = l74;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l75));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l70, 8u32)?;
                            l44 = s_i32_0;
                            l76 = 1116039i64;
                            l77 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_3;
                            ops::i64_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, l3, l44, l27, l78, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
                            'blk_20: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l80 = l3;
                                    l81 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                                    l82 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store(vm, 0, l83, 0u32, l80)?;
                                    ops::i32_store8(vm, 0, l83, 4u32, l81)?;
                                    ops::i32_store(vm, 0, l83, 8u32, l82)?;
                                    l84 = l83;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l84));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                            l69 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                    'blk_21: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l3, l1, l69, l44, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l86 = l85;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
                            l88 = ops::i64_extend_i32_u(s_i32_0);
                            'blk_23: {
                                if ops::i64_ge_u(l88, 2i64) != 0 {
                                    l89 = 1114112i64;
                                    l90 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l91 = s_i32_2;
                                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l87, 0i64, l91, host)?;
                                    l92 = 1116039i64;
                                    l93 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l94 = s_i32_1;
                                    ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                    ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l94, host)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            l95 = 1114112i64;
                                            vm.deduct_1(host)?;
                                            l96 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l97 = s_i32_2;
                                            ops::i64_store(vm, 0, l97, 0u32, l95)?;
                                            ops::i64_store(vm, 0, l97, 8u32, l96)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l87, ops::i64_sub(l88, 1i64), l97, host)?;
                                            l98 = 1116040i64;
                                            l99 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l100 = s_i32_1;
                                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l100, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l87, host)?;
                                }
                            }
                            l101 = s_i32_0;
                            vm.deduct_1(host)?;
                            'blk_26: {
                                if ops::i32_eqz(l101) != 0 {
                                    l102 = l3;
                                    l103 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 25i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 25i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l104, 16u32, 7310593875233369923i64)?;
                                    ops::i64_store(vm, 0, l104, 24u32, 2336921123735937138i64)?;
                                    ops::i64_store(vm, 0, l104, 32u32, 2338616625292667236i64)?;
                                    ops::i32_store8(vm, 0, l104, 40u32, 101i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
                                    l105 = s_i32_1;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 27i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 27i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l105, 16u32, 7022836270459283821i64)?;
                                    ops::i64_store(vm, 0, l105, 24u32, 6281786199504087404i64)?;
                                    ops::i64_store(vm, 0, l105, 32u32, 7453301734225302337i64)?;
                                    ops::i32_store8(vm, 0, l105, 40u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l105, 41u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l105, 42u32, 109i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l104, l105, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                    l106 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, l102)?;
                                    ops::i32_store8(vm, 0, l107, 4u32, l103)?;
                                    ops::i32_store(vm, 0, l107, 8u32, l106)?;
                                    l108 = l107;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l108));
                                } else {
                                }
                            }
                            l109 = l3;
                            l110 = l87;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            let __t6 = l109;
                            let __t7 = l110;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t6, __t7);
                        } else {
                        }
                    }
                    l111 = 1116333i64;
                    l112 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l113 = s_i32_3;
                    ops::i64_store(vm, 0, l113, 0u32, l111)?;
                    ops::i64_store(vm, 0, l113, 8u32, l112)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, l3, l44, l27, l113, host)?;
                    l114 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l114, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 4u32)?;
                    'blk_27: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l115 = l3;
                            l116 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l114, 12u32)?;
                            l117 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l118 = s_i32_0;
                            ops::i32_store(vm, 0, l118, 0u32, l115)?;
                            ops::i32_store8(vm, 0, l118, 4u32, l116)?;
                            ops::i32_store(vm, 0, l118, 8u32, l117)?;
                            l119 = l118;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l119));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l114, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l114, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l3, l1, s_i32_2, l44, host)?;
                            l120 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                            l3 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l120, 4u32)?;
                            'blk_29: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l121 = l120;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l121));
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l120, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 20usize, l3, s_i32_1, l44, host)?;
                            l122 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                            l123 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l123, 4u32)?;
                            'blk_30: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l124 = l123;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l124));
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l123, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, s_i32_1, l44, host)?;
                            l125 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                            l126 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l126));
                        } else {
                        }
                    }
                } else {
                }
            }
            l127 = 1114112i64;
            l128 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l129 = s_i32_4;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l129, 0u32, l127)?;
            ops::i64_store(vm, 0, l129, 8u32, l128)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l130 = s_i32_6;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 21usize, l3, l1, 0i64, 0i32, l129, 0i64, l130, host)?;
            l131 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l131, 4u32)?;
            'blk_31: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l132 = l3;
                    l133 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l131, 24u32)?;
                    l134 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, l132)?;
                    ops::i32_store8(vm, 0, l135, 4u32, l133)?;
                    ops::i32_store(vm, 0, l135, 8u32, l134)?;
                    l136 = l135;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l136));
                } else {
                }
            }
            l137 = 1116333i64;
            l138 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l139 = s_i32_1;
            ops::i64_store(vm, 0, l139, 0u32, l137)?;
            ops::i64_store(vm, 0, l139, 8u32, l138)?;
            l140 = l139;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l141 = s_i32_1;
            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
            ops::i32_store(vm, 0, l141, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l141, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l141, 16u32, l140)?;
            l142 = 1116304i64;
            l143 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l144 = s_i32_2;
            ops::i64_store(vm, 0, l144, 0u32, l142)?;
            ops::i64_store(vm, 0, l144, 8u32, l143)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l3, l141, l144, host)?;
            l145 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l145, 4u32)?;
            'blk_32: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l146 = l3;
                    l147 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l145, 12u32)?;
                    l148 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l149 = s_i32_0;
                    ops::i32_store(vm, 0, l149, 0u32, l146)?;
                    ops::i32_store8(vm, 0, l149, 4u32, l147)?;
                    ops::i32_store(vm, 0, l149, 8u32, l148)?;
                    l150 = l149;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l150));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l145, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_33: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l151 = l3;
                    l152 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l131, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                    l153 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, l151)?;
                    ops::i32_store8(vm, 0, l154, 4u32, l152)?;
                    ops::i32_store(vm, 0, l154, 8u32, l153)?;
                    l155 = l154;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l155));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l131, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, s_i32_0, host)?;
            l156 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 20usize, l3, l156, l44, host)?;
            l157 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l157, 0u32)?;
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l158, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 4u32)?;
            'blk_34: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l159 = l158;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l159));
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l158, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, s_i32_1, l44, host)?;
            l160 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l160, 0u32)?;
            l161 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l161));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 20usize, l3, l1, l44, host)?;
    l162 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l162, 0u32)?;
    l163 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l163, 4u32)?;
    'blk_35: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l164 = l163;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l164));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l163, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, s_i32_1, l44, host)?;
    l165 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l165, 0u32)?;
    l166 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l166));
    }

    #[inline(never)]
    pub fn f_7eacdc5611e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7eacdc5611e5_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_768a01371b48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    l1 = 8590030064i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_07e03cb0215c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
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
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    l7 = 0i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l6 = l9;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l6 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    l12 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_4: {
                        if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l13 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
                            l14 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l15 = s_i32_0;
                            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                            ops::i32_store(vm, 0, l15, 4u32, l14)?;
                            s_i32_0 = l15;
                        } else {
                            l16 = 0i32;
                            l17 = 0i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            s_i32_0 = l21;
                        }
                    }
                    l22 = s_i32_0;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                        } else {
                            s_i32_0 = l26;
                        }
                    }
                    l6 = s_i32_0;
                } else {
                }
            }
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 12u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            l27 = 0i64;
            l28 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l29, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l30 = s_i32_0;
            l31 = l30;
            l32 = l30;
            l33 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l32)?;
            ops::i32_store8(vm, 0, l36, 4u32, l33)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l31)?;
            ops::i32_store(vm, 0, l39, 4u32, l37)?;
            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l40);
        } else {
        }
    }
    l41 = 1116720i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l43, 0i32, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l45 = s_i32_0;
            l46 = l45;
            l47 = l45;
            l48 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l47)?;
            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
            ops::i32_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            l52 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l46)?;
            ops::i32_store(vm, 0, l53, 4u32, l51)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l54);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l55 = 1116720i64;
            l56 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_1;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l58 = s_i32_2;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l59 = s_i32_3;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, l57, l58, l59, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l62 = s_i32_0;
                    l63 = l62;
                    l64 = l62;
                    l65 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 12u32)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l64)?;
                    ops::i32_store8(vm, 0, l67, 4u32, l65)?;
                    ops::i32_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    l69 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l63)?;
                    ops::i32_store(vm, 0, l70, 4u32, l68)?;
                    ops::i32_store8(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l71);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l61, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, l2, host)?;
                    l72 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l72, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                    l73 = s_i32_0;
                    l74 = l73;
                    l75 = l72;
                    l76 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l77 = s_i32_0;
                    vm.memory_copy(0, 0, l77, l75, 12i32, host)?;
                    ops::i32_store(vm, 0, l77, 0u32, l76)?;
                    l78 = l77;
                    l79 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, l74)?;
                    ops::i32_store(vm, 0, l80, 4u32, l78)?;
                    ops::i32_store8(vm, 0, l80, 8u32, l79)?;
                    l81 = l80;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l81);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 11usize, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l82, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l82, host)?;
            l83 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l83, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
                    l84 = s_i32_0;
                    l85 = 1116720i64;
                    l86 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l87 = s_i32_1;
                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    vm.deduct_1(host)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l88 = s_i32_2;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l89 = s_i32_3;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l84, l87, l88, l89, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                    l84 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l84, host)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                            l92 = s_i32_0;
                            l93 = l92;
                            l94 = l92;
                            l95 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l91, 12u32)?;
                            l96 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l97 = s_i32_0;
                            ops::i32_store(vm, 0, l97, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l97, 4u32, l95)?;
                            ops::i32_store(vm, 0, l97, 8u32, l96)?;
                            l98 = l97;
                            l99 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, l93)?;
                            ops::i32_store(vm, 0, l100, 4u32, l98)?;
                            ops::i32_store8(vm, 0, l100, 8u32, l99)?;
                            l101 = l100;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l101);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l91, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, l2, host)?;
                            l102 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l102, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                            l103 = s_i32_0;
                            l104 = l103;
                            l105 = l102;
                            l106 = l103;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l107 = s_i32_0;
                            vm.memory_copy(0, 0, l107, l105, 12i32, host)?;
                            ops::i32_store(vm, 0, l107, 0u32, l106)?;
                            l108 = l107;
                            l109 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, l104)?;
                            ops::i32_store(vm, 0, l110, 4u32, l108)?;
                            ops::i32_store8(vm, 0, l110, 8u32, l109)?;
                            l111 = l110;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l111);
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
    l112 = s_i32_0;
    l113 = l112;
    l114 = l112;
    l115 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l116 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    l117 = l116;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, l114)?;
    ops::i32_store8(vm, 0, l118, 4u32, l115)?;
    ops::i32_store(vm, 0, l118, 8u32, l117)?;
    l119 = l118;
    l120 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l121 = s_i32_0;
    ops::i32_store(vm, 0, l121, 0u32, l113)?;
    ops::i32_store(vm, 0, l121, 4u32, l119)?;
    ops::i32_store8(vm, 0, l121, 8u32, l120)?;
    l122 = l121;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l122);
    }

    #[inline(never)]
    pub fn f_1cbc5dda1f23_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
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
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l7 = s_i32_0;
    'blk_4: {
        if l7 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
            l8 = s_i32_0;
            l9 = 1116720i64;
            l10 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l11, host)?;
            l12 = 1114376i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, l4, s_i32_2, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 8u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
                } else {
                }
            }
        } else {
        }
    }
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l6, 0i64, l19, host)?;
    l20 = s_i32_0;
    l21 = 1116050i64;
    l22 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l23 = s_i32_2;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, l20, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l25 = l4;
            l26 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l25)?;
            ops::i32_store8(vm, 0, l28, 4u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 5u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l30 = l4;
            l31 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l30;
            let __t1 = l31;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 12usize, __t0, __t1);
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l32 = s_i32_3;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 13usize, l4, l6, 1i64, l32, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l34 = l4;
            l35 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l33, 24u32)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l34)?;
            ops::i32_store8(vm, 0, l37, 4u32, l35)?;
            ops::i32_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l33, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l4, s_i32_1, host)?;
    l39 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l4, s_i32_1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l40 = l4;
            l41 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l42 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l40)?;
            ops::i32_store8(vm, 0, l43, 4u32, l41)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l45 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l33, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l6, s_i64_1, host)?;
    l46 = s_i64_0;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
    'blk_10: {
        if ops::i64_ge_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l47 = l4;
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 54i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l49, 24u32, 2338328219547684975i64)?;
            ops::i64_store(vm, 0, l49, 32u32, 2334956331002456429i64)?;
            ops::i64_store(vm, 0, l49, 40u32, 7454127484640130153i64)?;
            ops::i32_store8(vm, 0, l49, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l49, 49u32, 116i32)?;
            ops::i32_store8(vm, 0, l49, 50u32, 32i32)?;
            ops::i32_store8(vm, 0, l49, 51u32, 40i32)?;
            ops::i32_store8(vm, 0, l49, 52u32, 91i32)?;
            ops::i32_store8(vm, 0, l49, 53u32, 118i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 42i32, host)?;
            l50 = s_i32_1;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l50, 16u32, 2340781491832056929i64)?;
            ops::i64_store(vm, 0, l50, 24u32, 7161954231051903323i64)?;
            ops::i64_store(vm, 0, l50, 32u32, 7021786302599145821i64)?;
            ops::i32_store8(vm, 0, l50, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l50, 41u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l49, l50, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l47)?;
            ops::i32_store8(vm, 0, l52, 4u32, l48)?;
            ops::i32_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
        } else {
        }
    }
    l54 = l6;
    l55 = l46;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l56 = ops::i64_extend_i32_u(s_i32_0);
    'blk_11: {
        if ops::i64_le_u(l55, l56) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l54, 4u32)?;
            s_i32_0 = ops::i64_le_u(l56, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l57 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 19usize, l54, l55, l56, host)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l57)?;
            ops::i32_store(vm, 0, l59, 4u32, l58)?;
            s_i32_0 = l59;
        } else {
            l60 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l63 = s_i32_0;
            ops::i32_store8(vm, 0, l63, 0u32, l60)?;
            ops::i32_store(vm, 0, l63, 4u32, l62)?;
            s_i32_0 = l63;
        }
    }
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
            l65 = s_i32_0;
            s_i32_0 = l65;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            s_i32_0 = l66;
        }
    }
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l68 = s_i32_0;
    l69 = 1116720i64;
    l70 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l71 = s_i32_1;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l68, l71, host)?;
    l72 = 1114376i64;
    l73 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l74 = s_i32_1;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l74, l67, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l68, s_i32_1, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l68, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, l45, s_i32_2, host)?;
    l75 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 8u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
            l76 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l76));
        } else {
        }
    }
    vm.enter_call()?;
    let __call_res = Self::f_1cbc5dda1f23(vm, dispatch, g_map, c_map, l45, l67, host);
    vm.exit_call();
    s_i32_0 = __call_res?;
    l77 = s_i32_0;
    l78 = l77;
    s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l77, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l80 = s_i32_0;
    vm.deduct_1(host)?;
    vm.memory_copy(0, 0, l80, l78, 12i32, host)?;
    ops::i32_store(vm, 0, l80, 0u32, l79)?;
    l81 = l80;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l81));
    }

    #[inline(never)]
    pub fn f_1cbc5dda1f23(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1cbc5dda1f23_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_074b80a60f8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l0, host)?;
    l2 = s_i32_0;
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
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l9 = s_i32_0;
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
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l16)?;
    ops::i32_store(vm, 0, l20, 4u32, l17)?;
    ops::i32_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_bff5e93963b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    l1 = 8590029525i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_c066d5d92269(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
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
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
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
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l31 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64);
    'blk_10: {
        if l31 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)), host)?;
            l32 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l32, l30, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l32, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
        } else {
            s_i32_0 = l30;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    l34 = ops::i64_extend_i32_u(s_i32_0);
    'blk_11: {
        if l31 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l30, l0, l33, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l33, host)?;
        }
    }
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, 0i32, l34, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l37 = s_i32_0;
    l38 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l38, l34)) != 0 {
                break 'blk_12;
            }
            l39 = -1i64;
            l40 = 0i64;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l40, l34)) != 0 {
                        break 'blk_14;
                    }
                    l41 = l40;
                    s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                    'blk_16: {
                        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l42 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l41, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l44, 1u32, l43)?;
                            s_i32_0 = l44;
                        } else {
                            l45 = 0i32;
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l47, 1u32, l46)?;
                            s_i32_0 = l47;
                        }
                    }
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 1u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = l49;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l50 = s_i32_0;
                    'blk_18: {
                        if ops::i32_eqz(l50) != 0 {
                            l51 = 1i32;
                            l52 = l35;
                            l53 = l40;
                            s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                            'blk_19: {
                                if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l54 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l52, l53, host)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                    s_i32_0 = l56;
                                } else {
                                    l57 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                    l59 = l58;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l60 = s_i32_0;
                                    ops::i32_store8(vm, 0, l60, 0u32, l57)?;
                                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                                    s_i32_0 = l60;
                                }
                            }
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    l62 = s_i32_0;
                                    l63 = l62;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                    l64 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                                    l65 = s_i32_0;
                                    l66 = 0i32;
                                    'blk_21: {
                                        'blk_22: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l66, l65) != 0 {
                                                break 'blk_21;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 8i32)), 0u32)?;
                                            l67 = s_i64_0;
                                            'blk_23: {
                                                l68 = l67;
                                                s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                                                'blk_24: {
                                                    if ops::i64_lt_u(l68, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l69 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l68, host)?;
                                                        l70 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l71 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l71, 0u32, l69)?;
                                                        ops::i32_store8(vm, 0, l71, 1u32, l70)?;
                                                        s_i32_0 = l71;
                                                    } else {
                                                        l72 = 0i32;
                                                        l73 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l74 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l74, 0u32, l72)?;
                                                        ops::i32_store8(vm, 0, l74, 1u32, l73)?;
                                                        s_i32_0 = l74;
                                                    }
                                                }
                                                l75 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                                'blk_25: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l75, 1u32)?;
                                                        l76 = s_i32_0;
                                                        s_i32_0 = l76;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l77 = s_i32_0;
                                                'blk_26: {
                                                    if ops::i32_eqz(l77) != 0 {
                                                        l51 = 0i32;
                                                        break 'blk_21;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l66 = ops::i32_add(l66, 1i32);
                                            continue 'blk_22;
                                            break 'blk_22;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_27: {
                                if l51 != 0 {
                                    l39 = l40;
                                    break 'blk_14;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l40 = ops::i64_add(l40, 1i64);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            'blk_28: {
                if ops::i64_eq(l39, -1i64) != 0 {
                    l78 = 0i64;
                    'blk_29: {
                        'blk_30: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l78, l34)) != 0 {
                                break 'blk_29;
                            }
                            l79 = l78;
                            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                            'blk_31: {
                                if ops::i64_lt_u(l79, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l80 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l79, host)?;
                                    l81 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                                    ops::i32_store8(vm, 0, l82, 1u32, l81)?;
                                    s_i32_0 = l82;
                                } else {
                                    l83 = 0i32;
                                    l84 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                                    ops::i32_store8(vm, 0, l85, 1u32, l84)?;
                                    s_i32_0 = l85;
                                }
                            }
                            l86 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 1u32)?;
                                    l87 = s_i32_0;
                                    s_i32_0 = l87;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l88 = s_i32_0;
                            l89 = l33;
                            l90 = l78;
                            s_i32_1 = ops::i32_load(vm, 0, l89, 4u32)?;
                            'blk_33: {
                                if ops::i64_lt_u(l90, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l91 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l89, l90, host)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store8(vm, 0, l93, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l93, 4u32, l92)?;
                                    s_i32_0 = l93;
                                } else {
                                    l94 = 0i32;
                                    l95 = 0i32;
                                    l96 = 0i32;
                                    l97 = 0i32;
                                    l98 = 0i32;
                                    l99 = 0i32;
                                    l100 = 0i32;
                                    l101 = 0i64;
                                    l102 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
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
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                    l118 = l117;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l119 = s_i32_0;
                                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                    l120 = l119;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i32_store8(vm, 0, l121, 0u32, l95)?;
                                    ops::i32_store8(vm, 0, l121, 1u32, l96)?;
                                    ops::i32_store8(vm, 0, l121, 2u32, l97)?;
                                    ops::i32_store8(vm, 0, l121, 3u32, l98)?;
                                    ops::i32_store8(vm, 0, l121, 4u32, l99)?;
                                    ops::i32_store8(vm, 0, l121, 5u32, l100)?;
                                    ops::i32_store(vm, 0, l121, 8u32, l104)?;
                                    ops::i32_store(vm, 0, l121, 12u32, l106)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l121, 16u32, l108)?;
                                    ops::i32_store(vm, 0, l121, 20u32, l110)?;
                                    ops::i32_store(vm, 0, l121, 24u32, l112)?;
                                    ops::i32_store(vm, 0, l121, 28u32, l114)?;
                                    ops::i32_store(vm, 0, l121, 32u32, l116)?;
                                    ops::i32_store(vm, 0, l121, 36u32, l118)?;
                                    ops::i32_store(vm, 0, l121, 40u32, l120)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store8(vm, 0, l123, 0u32, l94)?;
                                    ops::i32_store(vm, 0, l123, 4u32, l122)?;
                                    s_i32_0 = l123;
                                }
                            }
                            l124 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l124, 0u32)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
                                    l125 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l126 = s_i32_0;
                            'blk_35: {
                                if ops::i32_eqz(l88) != 0 {
                                    s_i32_0 = l126;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    l39 = l78;
                                    break 'blk_29;
                                } else {
                                }
                            }
                            l78 = ops::i64_add(l78, 1i64);
                            continue 'blk_30;
                            break 'blk_30;
                        }
                    }
                } else {
                }
            }
            'blk_37: {
                if ops::i64_eq(l39, -1i64) != 0 {
                    l127 = 0i64;
                    'blk_38: {
                        'blk_39: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l127, l34)) != 0 {
                                break 'blk_38;
                            }
                            l128 = l127;
                            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                            'blk_40: {
                                if ops::i64_lt_u(l128, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l129 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l128, host)?;
                                    l130 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l131, 1u32, l130)?;
                                    s_i32_0 = l131;
                                } else {
                                    l132 = 0i32;
                                    l133 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l134 = s_i32_0;
                                    ops::i32_store8(vm, 0, l134, 0u32, l132)?;
                                    ops::i32_store8(vm, 0, l134, 1u32, l133)?;
                                    s_i32_0 = l134;
                                }
                            }
                            l135 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
                            'blk_41: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l135, 1u32)?;
                                    l136 = s_i32_0;
                                    s_i32_0 = l136;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l137 = s_i32_0;
                            'blk_42: {
                                if ops::i32_eqz(l137) != 0 {
                                    l39 = l127;
                                    break 'blk_38;
                                } else {
                                }
                            }
                            l127 = ops::i64_add(l127, 1i64);
                            continue 'blk_39;
                            break 'blk_39;
                        }
                    }
                } else {
                }
            }
            'blk_43: {
                if ops::i64_eq(l39, -1i64) != 0 {
                    break 'blk_12;
                } else {
                }
            }
            l138 = l39;
            l139 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
            'blk_44: {
                if ops::i64_lt_u(l138, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l36, l138, l139, host)?;
                    l140 = 1i32;
                    l141 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l142 = s_i32_0;
                    ops::i32_store8(vm, 0, l142, 0u32, l140)?;
                    ops::i32_store8(vm, 0, l142, 1u32, l141)?;
                    s_i32_0 = l142;
                } else {
                    l143 = 0i32;
                    l144 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store8(vm, 0, l145, 0u32, l143)?;
                    ops::i32_store8(vm, 0, l145, 1u32, l144)?;
                    s_i32_0 = l145;
                }
            }
            l146 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
            'blk_45: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 1u32)?;
                    l147 = s_i32_0;
                }
            }
            l148 = l33;
            l149 = l39;
            s_i32_1 = ops::i32_load(vm, 0, l148, 4u32)?;
            'blk_46: {
                if ops::i64_lt_u(l149, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l150 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l148, l149, host)?;
                    l151 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l152 = s_i32_0;
                    ops::i32_store8(vm, 0, l152, 0u32, l150)?;
                    ops::i32_store(vm, 0, l152, 4u32, l151)?;
                    s_i32_0 = l152;
                } else {
                    l153 = 0i32;
                    l154 = 0i32;
                    l155 = 0i32;
                    l156 = 0i32;
                    l157 = 0i32;
                    l158 = 0i32;
                    l159 = 0i32;
                    l160 = 0i64;
                    l161 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l162 = s_i32_0;
                    ops::i64_store(vm, 0, l162, 0u32, l160)?;
                    ops::i64_store(vm, 0, l162, 8u32, l161)?;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                    l179 = l178;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l180 = s_i32_0;
                    ops::i32_store8(vm, 0, l180, 0u32, l154)?;
                    ops::i32_store8(vm, 0, l180, 1u32, l155)?;
                    ops::i32_store8(vm, 0, l180, 2u32, l156)?;
                    ops::i32_store8(vm, 0, l180, 3u32, l157)?;
                    ops::i32_store8(vm, 0, l180, 4u32, l158)?;
                    ops::i32_store8(vm, 0, l180, 5u32, l159)?;
                    ops::i32_store(vm, 0, l180, 8u32, l163)?;
                    ops::i32_store(vm, 0, l180, 12u32, l165)?;
                    ops::i32_store(vm, 0, l180, 16u32, l167)?;
                    ops::i32_store(vm, 0, l180, 20u32, l169)?;
                    ops::i32_store(vm, 0, l180, 24u32, l171)?;
                    ops::i32_store(vm, 0, l180, 28u32, l173)?;
                    ops::i32_store(vm, 0, l180, 32u32, l175)?;
                    ops::i32_store(vm, 0, l180, 36u32, l177)?;
                    ops::i32_store(vm, 0, l180, 40u32, l179)?;
                    l181 = l180;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l182 = s_i32_0;
                    ops::i32_store8(vm, 0, l182, 0u32, l153)?;
                    ops::i32_store(vm, 0, l182, 4u32, l181)?;
                    s_i32_0 = l182;
                }
            }
            l183 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l183, 0u32)?;
            'blk_47: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l183, 4u32)?;
                    l184 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l184, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l37, s_i32_1, host)?;
                } else {
                }
            }
            l38 = ops::i64_add(l38, 1i64);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    'blk_48: {
        if ops::i32_eqz(l31) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l37, l2, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l37, host)?;
    l185 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l185);
    }

    #[inline(never)]
    pub fn f_9c9c13087bab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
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
    let mut l108: i64 = 0i64;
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
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = ops::i64_sub(l5, 1i64);
    l9 = 0i32;
    l10 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l4)) != 0 {
                break 'blk_2;
            }
            l11 = l6;
            l12 = l10;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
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
                    l22 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l24 = s_i32_0;
                    l25 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l25, l24) != 0 {
                                break 'blk_6;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 8i32)), 0u32)?;
                            l26 = s_i64_0;
                            'blk_8: {
                                'blk_9: {
                                    if ops::i64_eq(l26, l8) != 0 {
                                        l9 = 1i32;
                                        break 'blk_6;
                                    } else {
                                    }
                                }
                            }
                            l25 = ops::i32_add(l25, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                } else {
                }
            }
            'blk_10: {
                if l9 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l5, host)?;
    l27 = s_i32_0;
    l28 = 0i64;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l28, l5)) != 0 {
                break 'blk_11;
            }
            'blk_13: {
                if ops::i64_lt_u(l28, l4) != 0 {
                    l29 = l6;
                    l30 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l39, host)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_1;
                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l40, host)?;
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, 0i32, l5, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 8i64, host)?;
                    l42 = s_i32_0;
                    l43 = l6;
                    l44 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                    'blk_16: {
                        if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l43, l44, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store(vm, 0, l47, 4u32, l46)?;
                            s_i32_0 = l47;
                        } else {
                            l48 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            l50 = l49;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                            ops::i32_store(vm, 0, l51, 4u32, l50)?;
                            s_i32_0 = l51;
                        }
                    }
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                            l53 = s_i32_0;
                            l54 = l53;
                            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                            l55 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                            l56 = s_i32_0;
                            l57 = 0i32;
                            'blk_18: {
                                'blk_19: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l57, l56) != 0 {
                                        break 'blk_18;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l55, ops::i32_mul(l57, 8i32)), 0u32)?;
                                    l58 = s_i64_0;
                                    'blk_20: {
                                        'blk_21: {
                                            if ops::i64_lt_u(l58, l28) != 0 {
                                                l59 = l58;
                                                l60 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                'blk_22: {
                                                    if ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l41, l59, l60, host)?;
                                                        l61 = 1i32;
                                                        l62 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l63 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                                        ops::i32_store8(vm, 0, l63, 1u32, l62)?;
                                                        s_i32_0 = l63;
                                                    } else {
                                                        l64 = 0i32;
                                                        l65 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l66 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                                                        ops::i32_store8(vm, 0, l66, 1u32, l65)?;
                                                        s_i32_0 = l66;
                                                    }
                                                }
                                                l67 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                                                'blk_23: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l67, 1u32)?;
                                                        l68 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l42, l58, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l57 = ops::i32_add(l57, 1i32);
                                    continue 'blk_19;
                                    break 'blk_19;
                                }
                            }
                        } else {
                        }
                    }
                    l69 = l2;
                    l70 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l69, 4u32)?;
                    'blk_24: {
                        if ops::i64_lt_u(l70, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l71 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l69, l70, host)?;
                            l72 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store8(vm, 0, l73, 0u32, l71)?;
                            ops::i32_store(vm, 0, l73, 4u32, l72)?;
                            s_i32_0 = l73;
                        } else {
                            l74 = 0i32;
                            l75 = 0i32;
                            l76 = 0i32;
                            l77 = 0i32;
                            l78 = 0i32;
                            l79 = 0i32;
                            l80 = 0i32;
                            l81 = 0i64;
                            l82 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            l86 = l85;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                            l88 = l87;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l89 = s_i32_0;
                            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                            l90 = l89;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l91 = s_i32_0;
                            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                            l92 = l91;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l93 = s_i32_0;
                            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                            l94 = l93;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l95 = s_i32_0;
                            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                            l96 = l95;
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
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                            l100 = l99;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l101 = s_i32_0;
                            ops::i32_store8(vm, 0, l101, 0u32, l75)?;
                            ops::i32_store8(vm, 0, l101, 1u32, l76)?;
                            ops::i32_store8(vm, 0, l101, 2u32, l77)?;
                            ops::i32_store8(vm, 0, l101, 3u32, l78)?;
                            ops::i32_store8(vm, 0, l101, 4u32, l79)?;
                            ops::i32_store8(vm, 0, l101, 5u32, l80)?;
                            ops::i32_store(vm, 0, l101, 8u32, l84)?;
                            ops::i32_store(vm, 0, l101, 12u32, l86)?;
                            ops::i32_store(vm, 0, l101, 16u32, l88)?;
                            ops::i32_store(vm, 0, l101, 20u32, l90)?;
                            ops::i32_store(vm, 0, l101, 24u32, l92)?;
                            ops::i32_store(vm, 0, l101, 28u32, l94)?;
                            ops::i32_store(vm, 0, l101, 32u32, l96)?;
                            ops::i32_store(vm, 0, l101, 36u32, l98)?;
                            ops::i32_store(vm, 0, l101, 40u32, l100)?;
                            l102 = l101;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l103 = s_i32_0;
                            ops::i32_store8(vm, 0, l103, 0u32, l74)?;
                            ops::i32_store(vm, 0, l103, 4u32, l102)?;
                            s_i32_0 = l103;
                        }
                    }
                    l104 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                            l105 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l105, 12u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            s_i32_0 = l106;
                        }
                    }
                    l107 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l108 = l4;
                            'blk_27: {
                                'blk_28: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l108, l28)) != 0 {
                                        break 'blk_27;
                                    }
                                    l109 = l108;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_29: {
                                        if ops::i64_lt_u(l109, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l110 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l41, l109, host)?;
                                            l111 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l112 = s_i32_0;
                                            ops::i32_store8(vm, 0, l112, 0u32, l110)?;
                                            ops::i32_store8(vm, 0, l112, 1u32, l111)?;
                                            s_i32_0 = l112;
                                        } else {
                                            l113 = 0i32;
                                            l114 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l115 = s_i32_0;
                                            ops::i32_store8(vm, 0, l115, 0u32, l113)?;
                                            ops::i32_store8(vm, 0, l115, 1u32, l114)?;
                                            s_i32_0 = l115;
                                        }
                                    }
                                    l116 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l116, 1u32)?;
                                            l117 = s_i32_0;
                                            s_i32_0 = l117;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l118 = s_i32_0;
                                    'blk_31: {
                                        if ops::i32_eqz(l118) != 0 {
                                            l119 = l2;
                                            l120 = l108;
                                            s_i32_1 = ops::i32_load(vm, 0, l119, 4u32)?;
                                            'blk_32: {
                                                if ops::i64_lt_u(l120, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l121 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l119, l120, host)?;
                                                    l122 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l123 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l123, 0u32, l121)?;
                                                    ops::i32_store(vm, 0, l123, 4u32, l122)?;
                                                    s_i32_0 = l123;
                                                } else {
                                                    l124 = 0i32;
                                                    l125 = 0i32;
                                                    l126 = 0i32;
                                                    l127 = 0i32;
                                                    l128 = 0i32;
                                                    l129 = 0i32;
                                                    l130 = 0i32;
                                                    l131 = 0i64;
                                                    l132 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l133 = s_i32_0;
                                                    ops::i64_store(vm, 0, l133, 0u32, l131)?;
                                                    ops::i64_store(vm, 0, l133, 8u32, l132)?;
                                                    l134 = l133;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l135 = s_i32_0;
                                                    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                                                    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                                                    l136 = l135;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l137 = s_i32_0;
                                                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                                    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                                    l138 = l137;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l139 = s_i32_0;
                                                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                                    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                                    l140 = l139;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l141 = s_i32_0;
                                                    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                                                    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                                                    l142 = l141;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l143 = s_i32_0;
                                                    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                                                    ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                                                    l144 = l143;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l145 = s_i32_0;
                                                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                                                    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                                                    l146 = l145;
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
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l151 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l151, 0u32, l125)?;
                                                    ops::i32_store8(vm, 0, l151, 1u32, l126)?;
                                                    ops::i32_store8(vm, 0, l151, 2u32, l127)?;
                                                    ops::i32_store8(vm, 0, l151, 3u32, l128)?;
                                                    ops::i32_store8(vm, 0, l151, 4u32, l129)?;
                                                    ops::i32_store8(vm, 0, l151, 5u32, l130)?;
                                                    ops::i32_store(vm, 0, l151, 8u32, l134)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l151, 12u32, l136)?;
                                                    ops::i32_store(vm, 0, l151, 16u32, l138)?;
                                                    ops::i32_store(vm, 0, l151, 20u32, l140)?;
                                                    ops::i32_store(vm, 0, l151, 24u32, l142)?;
                                                    ops::i32_store(vm, 0, l151, 28u32, l144)?;
                                                    ops::i32_store(vm, 0, l151, 32u32, l146)?;
                                                    ops::i32_store(vm, 0, l151, 36u32, l148)?;
                                                    ops::i32_store(vm, 0, l151, 40u32, l150)?;
                                                    l152 = l151;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l153 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l153, 0u32, l124)?;
                                                    ops::i32_store(vm, 0, l153, 4u32, l152)?;
                                                    s_i32_0 = l153;
                                                }
                                            }
                                            l154 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l154, 0u32)?;
                                            'blk_33: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l154, 4u32)?;
                                                    l155 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l155, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l107, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l156 = s_i32_0;
                                            'blk_34: {
                                                if l156 != 0 {
                                                    l157 = l108;
                                                    l158 = 1i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                    'blk_35: {
                                                        if ops::i64_lt_u(l157, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l41, l157, l158, host)?;
                                                            l159 = 1i32;
                                                            l160 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l161 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l161, 0u32, l159)?;
                                                            ops::i32_store8(vm, 0, l161, 1u32, l160)?;
                                                            s_i32_0 = l161;
                                                        } else {
                                                            l162 = 0i32;
                                                            l163 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l164 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l164, 0u32, l162)?;
                                                            ops::i32_store8(vm, 0, l164, 1u32, l163)?;
                                                            s_i32_0 = l164;
                                                        }
                                                    }
                                                    l165 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l165, 0u32)?;
                                                    'blk_36: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l165, 1u32)?;
                                                            l166 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l42, l108, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l108 = ops::i64_add(l108, 1i64);
                                    continue 'blk_28;
                                    break 'blk_28;
                                }
                            }
                        } else {
                        }
                    }
                    'blk_37: {
                        if ops::i64_eq(l28, l8) != 0 {
                            s_i32_0 = ops::i32_eqz(l9);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l167 = 0i64;
                            'blk_39: {
                                'blk_40: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l167, l8)) != 0 {
                                        break 'blk_39;
                                    }
                                    l168 = l167;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_41: {
                                        if ops::i64_lt_u(l168, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l169 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l41, l168, host)?;
                                            l170 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l171 = s_i32_0;
                                            ops::i32_store8(vm, 0, l171, 0u32, l169)?;
                                            ops::i32_store8(vm, 0, l171, 1u32, l170)?;
                                            s_i32_0 = l171;
                                        } else {
                                            l172 = 0i32;
                                            l173 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l174 = s_i32_0;
                                            ops::i32_store8(vm, 0, l174, 0u32, l172)?;
                                            ops::i32_store8(vm, 0, l174, 1u32, l173)?;
                                            s_i32_0 = l174;
                                        }
                                    }
                                    l175 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l175, 0u32)?;
                                    'blk_42: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l175, 1u32)?;
                                            l176 = s_i32_0;
                                            s_i32_0 = l176;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l177 = s_i32_0;
                                    'blk_43: {
                                        if ops::i32_eqz(l177) != 0 {
                                            l178 = l167;
                                            l179 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                            'blk_44: {
                                                if ops::i64_lt_u(l178, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l41, l178, l179, host)?;
                                                    l180 = 1i32;
                                                    l181 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l182 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l182, 0u32, l180)?;
                                                    ops::i32_store8(vm, 0, l182, 1u32, l181)?;
                                                    s_i32_0 = l182;
                                                } else {
                                                    l183 = 0i32;
                                                    l184 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l185 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l185, 0u32, l183)?;
                                                    ops::i32_store8(vm, 0, l185, 1u32, l184)?;
                                                    s_i32_0 = l185;
                                                }
                                            }
                                            l186 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l186, 0u32)?;
                                            'blk_45: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l186, 1u32)?;
                                                    l187 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l42, l167, host)?;
                                        } else {
                                        }
                                    }
                                    l167 = ops::i64_add(l167, 1i64);
                                    continue 'blk_40;
                                    break 'blk_40;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, s_i32_1, host)?;
                }
            }
            l28 = ops::i64_add(l28, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l27, host)?;
    l188 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l188);
    }

    #[inline(never)]
    pub fn f_18a1e220e700(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    l1 = 8590029560i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_76c11edb3c12(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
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
    let mut l55: i64 = 0i64;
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
    let mut l121: i32 = 0i32;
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
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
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
    let mut l150: i64 = 0i64;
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
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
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
    let mut l222: i64 = 0i64;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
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
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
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
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i64 = 0i64;
    let mut l272: i64 = 0i64;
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
    let mut l283: i64 = 0i64;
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
    let mut l294: i64 = 0i64;
    let mut l295: i64 = 0i64;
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
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i64 = 0i64;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i64 = 0i64;
    let mut l331: i64 = 0i64;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i64 = 0i64;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = ops::i64_sub(l5, 1i64);
    l9 = 0i32;
    l10 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l4)) != 0 {
                break 'blk_2;
            }
            l11 = l6;
            l12 = l10;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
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
                    l22 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l24 = s_i32_0;
                    l25 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l25, l24) != 0 {
                                break 'blk_6;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 8i32)), 0u32)?;
                            l26 = s_i64_0;
                            'blk_8: {
                                'blk_9: {
                                    if ops::i64_eq(l26, l8) != 0 {
                                        l9 = 1i32;
                                        break 'blk_6;
                                    } else {
                                    }
                                }
                            }
                            l25 = ops::i32_add(l25, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                } else {
                }
            }
            'blk_10: {
                if l9 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l5, host)?;
    l27 = s_i32_0;
    l28 = 0i64;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l28, l5)) != 0 {
                break 'blk_11;
            }
            'blk_13: {
                if ops::i64_lt_u(l28, l4) != 0 {
                    l29 = l6;
                    l30 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l39, host)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_1;
                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l40, host)?;
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, 0i32, l5, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 8i64, host)?;
                    l42 = s_i32_0;
                    l43 = l2;
                    l44 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                    'blk_16: {
                        if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l43, l44, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store(vm, 0, l47, 4u32, l46)?;
                            s_i32_0 = l47;
                        } else {
                            l48 = 0i32;
                            l49 = 0i32;
                            l50 = 0i32;
                            l51 = 0i32;
                            l52 = 0i32;
                            l53 = 0i32;
                            l54 = 0i32;
                            l55 = 0i64;
                            l56 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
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
                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                            l68 = l67;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            l74 = l73;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store8(vm, 0, l75, 0u32, l49)?;
                            ops::i32_store8(vm, 0, l75, 1u32, l50)?;
                            ops::i32_store8(vm, 0, l75, 2u32, l51)?;
                            ops::i32_store8(vm, 0, l75, 3u32, l52)?;
                            ops::i32_store8(vm, 0, l75, 4u32, l53)?;
                            ops::i32_store8(vm, 0, l75, 5u32, l54)?;
                            ops::i32_store(vm, 0, l75, 8u32, l58)?;
                            ops::i32_store(vm, 0, l75, 12u32, l60)?;
                            ops::i32_store(vm, 0, l75, 16u32, l62)?;
                            ops::i32_store(vm, 0, l75, 20u32, l64)?;
                            ops::i32_store(vm, 0, l75, 24u32, l66)?;
                            ops::i32_store(vm, 0, l75, 28u32, l68)?;
                            ops::i32_store(vm, 0, l75, 32u32, l70)?;
                            ops::i32_store(vm, 0, l75, 36u32, l72)?;
                            ops::i32_store(vm, 0, l75, 40u32, l74)?;
                            vm.deduct_1(host)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l48)?;
                            ops::i32_store(vm, 0, l77, 4u32, l76)?;
                            s_i32_0 = l77;
                        }
                    }
                    l78 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            s_i32_0 = l80;
                        }
                    }
                    l81 = s_i32_0;
                    l82 = l2;
                    l83 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                    'blk_18: {
                        if ops::i64_lt_u(l83, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l84 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l82, l83, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store8(vm, 0, l86, 0u32, l84)?;
                            ops::i32_store(vm, 0, l86, 4u32, l85)?;
                            s_i32_0 = l86;
                        } else {
                            l87 = 0i32;
                            l88 = 0i32;
                            l89 = 0i32;
                            l90 = 0i32;
                            l91 = 0i32;
                            l92 = 0i32;
                            l93 = 0i32;
                            l94 = 0i64;
                            l95 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i64_store(vm, 0, l96, 0u32, l94)?;
                            ops::i64_store(vm, 0, l96, 8u32, l95)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            l99 = l98;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            l105 = l104;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            l113 = l112;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l88)?;
                            ops::i32_store8(vm, 0, l114, 1u32, l89)?;
                            ops::i32_store8(vm, 0, l114, 2u32, l90)?;
                            ops::i32_store8(vm, 0, l114, 3u32, l91)?;
                            ops::i32_store8(vm, 0, l114, 4u32, l92)?;
                            ops::i32_store8(vm, 0, l114, 5u32, l93)?;
                            ops::i32_store(vm, 0, l114, 8u32, l97)?;
                            ops::i32_store(vm, 0, l114, 12u32, l99)?;
                            ops::i32_store(vm, 0, l114, 16u32, l101)?;
                            ops::i32_store(vm, 0, l114, 20u32, l103)?;
                            ops::i32_store(vm, 0, l114, 24u32, l105)?;
                            ops::i32_store(vm, 0, l114, 28u32, l107)?;
                            ops::i32_store(vm, 0, l114, 32u32, l109)?;
                            ops::i32_store(vm, 0, l114, 36u32, l111)?;
                            ops::i32_store(vm, 0, l114, 40u32, l113)?;
                            l115 = l114;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store8(vm, 0, l116, 0u32, l87)?;
                            ops::i32_store(vm, 0, l116, 4u32, l115)?;
                            s_i32_0 = l116;
                        }
                    }
                    l117 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l117, 0u32)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
                            l118 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l118, 32u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            s_i32_0 = l119;
                        }
                    }
                    l120 = s_i32_0;
                    l121 = l6;
                    l122 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l121, 4u32)?;
                    'blk_20: {
                        if ops::i64_lt_u(l122, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l123 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l121, l122, host)?;
                            l124 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                            ops::i32_store(vm, 0, l125, 4u32, l124)?;
                            s_i32_0 = l125;
                        } else {
                            l126 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l127 = s_i32_0;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            l128 = l127;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store8(vm, 0, l129, 0u32, l126)?;
                            ops::i32_store(vm, 0, l129, 4u32, l128)?;
                            s_i32_0 = l129;
                        }
                    }
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
                            l131 = s_i32_0;
                            l132 = l131;
                            s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                            l133 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
                            l134 = s_i32_0;
                            l135 = 0i32;
                            'blk_22: {
                                'blk_23: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l135, l134) != 0 {
                                        break 'blk_22;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l133, ops::i32_mul(l135, 8i32)), 0u32)?;
                                    l136 = s_i64_0;
                                    'blk_24: {
                                        l137 = ops::i64_lt_u(l136, l28);
                                        'blk_25: {
                                            if ops::i32_eqz(l137) != 0 {
                                                s_i32_0 = ops::i64_ne(l136, l28);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_26: {
                                            if s_i32_0 != 0 {
                                                l138 = l2;
                                                l139 = l136;
                                                s_i32_1 = ops::i32_load(vm, 0, l138, 4u32)?;
                                                'blk_27: {
                                                    if ops::i64_lt_u(l139, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l140 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l138, l139, host)?;
                                                        l141 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l142 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l142, 0u32, l140)?;
                                                        ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                                        s_i32_0 = l142;
                                                    } else {
                                                        l143 = 0i32;
                                                        l144 = 0i32;
                                                        l145 = 0i32;
                                                        l146 = 0i32;
                                                        l147 = 0i32;
                                                        l148 = 0i32;
                                                        l149 = 0i32;
                                                        l150 = 0i64;
                                                        l151 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l152 = s_i32_0;
                                                        ops::i64_store(vm, 0, l152, 0u32, l150)?;
                                                        ops::i64_store(vm, 0, l152, 8u32, l151)?;
                                                        l153 = l152;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l154 = s_i32_0;
                                                        ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                                                        ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                                                        l155 = l154;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l156 = s_i32_0;
                                                        ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                                        ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                                        l157 = l156;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l158 = s_i32_0;
                                                        ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                                        ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                                        l159 = l158;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l160 = s_i32_0;
                                                        ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                                                        ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                                                        l161 = l160;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l162 = s_i32_0;
                                                        ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                                                        ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                                                        l163 = l162;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l164 = s_i32_0;
                                                        ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                                                        ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                                                        l165 = l164;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l166 = s_i32_0;
                                                        ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                                                        ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                                                        l167 = l166;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l168 = s_i32_0;
                                                        ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                                                        ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                                                        l169 = l168;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                        l170 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l170, 0u32, l144)?;
                                                        ops::i32_store8(vm, 0, l170, 1u32, l145)?;
                                                        ops::i32_store8(vm, 0, l170, 2u32, l146)?;
                                                        ops::i32_store8(vm, 0, l170, 3u32, l147)?;
                                                        ops::i32_store8(vm, 0, l170, 4u32, l148)?;
                                                        ops::i32_store8(vm, 0, l170, 5u32, l149)?;
                                                        ops::i32_store(vm, 0, l170, 8u32, l153)?;
                                                        ops::i32_store(vm, 0, l170, 12u32, l155)?;
                                                        ops::i32_store(vm, 0, l170, 16u32, l157)?;
                                                        ops::i32_store(vm, 0, l170, 20u32, l159)?;
                                                        ops::i32_store(vm, 0, l170, 24u32, l161)?;
                                                        ops::i32_store(vm, 0, l170, 28u32, l163)?;
                                                        ops::i32_store(vm, 0, l170, 32u32, l165)?;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store(vm, 0, l170, 36u32, l167)?;
                                                        ops::i32_store(vm, 0, l170, 40u32, l169)?;
                                                        l171 = l170;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l172 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l172, 0u32, l143)?;
                                                        ops::i32_store(vm, 0, l172, 4u32, l171)?;
                                                        s_i32_0 = l172;
                                                    }
                                                }
                                                l173 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l173, 0u32)?;
                                                'blk_28: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                                                        l174 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l174, 12u32)?;
                                                    } else {
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l175 = s_i32_0;
                                                        ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                                                        ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                                                        s_i32_0 = l175;
                                                    }
                                                }
                                                l176 = s_i32_0;
                                                l177 = l2;
                                                l178 = l136;
                                                s_i32_1 = ops::i32_load(vm, 0, l177, 4u32)?;
                                                'blk_29: {
                                                    if ops::i64_lt_u(l178, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l179 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l177, l178, host)?;
                                                        l180 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l181 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l181, 0u32, l179)?;
                                                        ops::i32_store(vm, 0, l181, 4u32, l180)?;
                                                        s_i32_0 = l181;
                                                    } else {
                                                        l182 = 0i32;
                                                        l183 = 0i32;
                                                        l184 = 0i32;
                                                        l185 = 0i32;
                                                        l186 = 0i32;
                                                        l187 = 0i32;
                                                        l188 = 0i32;
                                                        l189 = 0i64;
                                                        l190 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l191 = s_i32_0;
                                                        ops::i64_store(vm, 0, l191, 0u32, l189)?;
                                                        ops::i64_store(vm, 0, l191, 8u32, l190)?;
                                                        l192 = l191;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l193 = s_i32_0;
                                                        ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                                                        ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                                                        l194 = l193;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l195 = s_i32_0;
                                                        ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                                                        ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                                                        l196 = l195;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l197 = s_i32_0;
                                                        ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                                                        ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                                                        l198 = l197;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l199 = s_i32_0;
                                                        ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                                                        ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                                                        l200 = l199;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l201 = s_i32_0;
                                                        ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
                                                        ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
                                                        l202 = l201;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l203 = s_i32_0;
                                                        ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                                                        ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                                                        l204 = l203;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l205 = s_i32_0;
                                                        ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                                                        ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                                                        l206 = l205;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l207 = s_i32_0;
                                                        ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
                                                        ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
                                                        l208 = l207;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                        l209 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l209, 0u32, l183)?;
                                                        ops::i32_store8(vm, 0, l209, 1u32, l184)?;
                                                        ops::i32_store8(vm, 0, l209, 2u32, l185)?;
                                                        ops::i32_store8(vm, 0, l209, 3u32, l186)?;
                                                        ops::i32_store8(vm, 0, l209, 4u32, l187)?;
                                                        ops::i32_store8(vm, 0, l209, 5u32, l188)?;
                                                        ops::i32_store(vm, 0, l209, 8u32, l192)?;
                                                        ops::i32_store(vm, 0, l209, 12u32, l194)?;
                                                        ops::i32_store(vm, 0, l209, 16u32, l196)?;
                                                        ops::i32_store(vm, 0, l209, 20u32, l198)?;
                                                        ops::i32_store(vm, 0, l209, 24u32, l200)?;
                                                        ops::i32_store(vm, 0, l209, 28u32, l202)?;
                                                        ops::i32_store(vm, 0, l209, 32u32, l204)?;
                                                        ops::i32_store(vm, 0, l209, 36u32, l206)?;
                                                        ops::i32_store(vm, 0, l209, 40u32, l208)?;
                                                        l210 = l209;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l211 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l211, 0u32, l182)?;
                                                        ops::i32_store(vm, 0, l211, 4u32, l210)?;
                                                        s_i32_0 = l211;
                                                    }
                                                }
                                                l212 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l212, 0u32)?;
                                                'blk_30: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l212, 4u32)?;
                                                        l213 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l213, 28u32)?;
                                                    } else {
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l214 = s_i32_0;
                                                        ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
                                                        ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
                                                        s_i32_0 = l214;
                                                    }
                                                }
                                                l215 = s_i32_0;
                                                l216 = l120;
                                                s_i32_0 = ops::i32_load(vm, 0, l216, 0u32)?;
                                                l217 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l216, 4u32)?;
                                                l218 = s_i32_0;
                                                l219 = 0i32;
                                                'blk_31: {
                                                    'blk_32: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_ge_u(l219, l218) != 0 {
                                                            break 'blk_31;
                                                        }
                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l217, ops::i32_mul(l219, 4i32)), 0u32)?;
                                                        l220 = s_i32_0;
                                                        'blk_33: {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l215, l220, host)?;
                                                            'blk_34: {
                                                                if s_i32_0 != 0 {
                                                                    l137 = 1i32;
                                                                    break 'blk_31;
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                        l219 = ops::i32_add(l219, 1i32);
                                                        continue 'blk_32;
                                                        break 'blk_32;
                                                    }
                                                }
                                                'blk_35: {
                                                    if ops::i32_eqz(l137) != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l176, 4u32)?;
                                                        'blk_36: {
                                                            if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l81, l176, host)?;
                                                                s_i32_0 = ops::i32_eqz(s_i32_0);
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_37: {
                                                    if s_i32_0 != 0 {
                                                        l221 = 0i32;
                                                        l222 = l4;
                                                        'blk_38: {
                                                            'blk_39: loop {
                                                                vm.deduct_1(host)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l222, l28)) != 0 {
                                                                    break 'blk_38;
                                                                }
                                                                l223 = l2;
                                                                l224 = l222;
                                                                s_i32_1 = ops::i32_load(vm, 0, l223, 4u32)?;
                                                                'blk_40: {
                                                                    if ops::i64_lt_u(l224, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        l225 = 1i32;
                                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l223, l224, host)?;
                                                                        l226 = s_i32_0;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                        l227 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l227, 0u32, l225)?;
                                                                        ops::i32_store(vm, 0, l227, 4u32, l226)?;
                                                                        s_i32_0 = l227;
                                                                    } else {
                                                                        l228 = 0i32;
                                                                        l229 = 0i32;
                                                                        l230 = 0i32;
                                                                        l231 = 0i32;
                                                                        l232 = 0i32;
                                                                        l233 = 0i32;
                                                                        l234 = 0i32;
                                                                        l235 = 0i64;
                                                                        l236 = 0i64;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l237 = s_i32_0;
                                                                        ops::i64_store(vm, 0, l237, 0u32, l235)?;
                                                                        ops::i64_store(vm, 0, l237, 8u32, l236)?;
                                                                        l238 = l237;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l239 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                                                                        ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                                                                        l240 = l239;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l241 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                                                                        ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                                                                        l242 = l241;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l243 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                                                                        ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                                                                        l244 = l243;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l245 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
                                                                        ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
                                                                        l246 = l245;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l247 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                                                                        ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                                                                        l248 = l247;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l249 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                                                                        ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                                                                        l250 = l249;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l251 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                                                                        ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                                                                        l252 = l251;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l253 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                                                                        ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                                                                        l254 = l253;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                                        l255 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l255, 0u32, l229)?;
                                                                        ops::i32_store8(vm, 0, l255, 1u32, l230)?;
                                                                        ops::i32_store8(vm, 0, l255, 2u32, l231)?;
                                                                        ops::i32_store8(vm, 0, l255, 3u32, l232)?;
                                                                        ops::i32_store8(vm, 0, l255, 4u32, l233)?;
                                                                        ops::i32_store8(vm, 0, l255, 5u32, l234)?;
                                                                        ops::i32_store(vm, 0, l255, 8u32, l238)?;
                                                                        ops::i32_store(vm, 0, l255, 12u32, l240)?;
                                                                        ops::i32_store(vm, 0, l255, 16u32, l242)?;
                                                                        ops::i32_store(vm, 0, l255, 20u32, l244)?;
                                                                        ops::i32_store(vm, 0, l255, 24u32, l246)?;
                                                                        ops::i32_store(vm, 0, l255, 28u32, l248)?;
                                                                        ops::i32_store(vm, 0, l255, 32u32, l250)?;
                                                                        ops::i32_store(vm, 0, l255, 36u32, l252)?;
                                                                        ops::i32_store(vm, 0, l255, 40u32, l254)?;
                                                                        l256 = l255;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                        l257 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l257, 0u32, l228)?;
                                                                        ops::i32_store(vm, 0, l257, 4u32, l256)?;
                                                                        s_i32_0 = l257;
                                                                    }
                                                                }
                                                                vm.deduct_1(host)?;
                                                                l258 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l258, 0u32)?;
                                                                'blk_41: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l258, 4u32)?;
                                                                        l259 = s_i32_0;
                                                                        s_i32_1 = ops::i32_load(vm, 0, l259, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l176, s_i32_1, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                                l260 = s_i32_0;
                                                                'blk_42: {
                                                                    if l260 != 0 {
                                                                        l221 = 1i32;
                                                                        break 'blk_38;
                                                                    } else {
                                                                    }
                                                                }
                                                                l222 = ops::i64_add(l222, 1i64);
                                                                continue 'blk_39;
                                                                break 'blk_39;
                                                            }
                                                        }
                                                        'blk_43: {
                                                            if ops::i32_eqz(l221) != 0 {
                                                                l137 = 1i32;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                        'blk_44: {
                                            if l137 != 0 {
                                                l261 = l136;
                                                l262 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                'blk_45: {
                                                    if ops::i64_lt_u(l261, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l41, l261, l262, host)?;
                                                        l263 = 1i32;
                                                        l264 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l265 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l265, 0u32, l263)?;
                                                        ops::i32_store8(vm, 0, l265, 1u32, l264)?;
                                                        s_i32_0 = l265;
                                                    } else {
                                                        l266 = 0i32;
                                                        l267 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l268 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l268, 0u32, l266)?;
                                                        ops::i32_store8(vm, 0, l268, 1u32, l267)?;
                                                        s_i32_0 = l268;
                                                    }
                                                }
                                                l269 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l269, 0u32)?;
                                                'blk_46: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l269, 1u32)?;
                                                        l270 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l42, l136, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l135 = ops::i32_add(l135, 1i32);
                                    continue 'blk_23;
                                    break 'blk_23;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                    'blk_47: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l271 = l4;
                            'blk_48: {
                                'blk_49: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l271, l28)) != 0 {
                                        break 'blk_48;
                                    }
                                    l272 = l271;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_50: {
                                        if ops::i64_lt_u(l272, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l273 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l41, l272, host)?;
                                            l274 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l275 = s_i32_0;
                                            ops::i32_store8(vm, 0, l275, 0u32, l273)?;
                                            ops::i32_store8(vm, 0, l275, 1u32, l274)?;
                                            s_i32_0 = l275;
                                        } else {
                                            l276 = 0i32;
                                            l277 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l278 = s_i32_0;
                                            ops::i32_store8(vm, 0, l278, 0u32, l276)?;
                                            ops::i32_store8(vm, 0, l278, 1u32, l277)?;
                                            s_i32_0 = l278;
                                        }
                                    }
                                    l279 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l279, 0u32)?;
                                    'blk_51: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l279, 1u32)?;
                                            l280 = s_i32_0;
                                            s_i32_0 = l280;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l281 = s_i32_0;
                                    'blk_52: {
                                        if ops::i32_eqz(l281) != 0 {
                                            l282 = l2;
                                            l283 = l271;
                                            s_i32_1 = ops::i32_load(vm, 0, l282, 4u32)?;
                                            'blk_53: {
                                                if ops::i64_lt_u(l283, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l284 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l282, l283, host)?;
                                                    l285 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l286 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l286, 0u32, l284)?;
                                                    ops::i32_store(vm, 0, l286, 4u32, l285)?;
                                                    s_i32_0 = l286;
                                                } else {
                                                    l287 = 0i32;
                                                    l288 = 0i32;
                                                    l289 = 0i32;
                                                    l290 = 0i32;
                                                    l291 = 0i32;
                                                    l292 = 0i32;
                                                    l293 = 0i32;
                                                    l294 = 0i64;
                                                    l295 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l296 = s_i32_0;
                                                    ops::i64_store(vm, 0, l296, 0u32, l294)?;
                                                    ops::i64_store(vm, 0, l296, 8u32, l295)?;
                                                    l297 = l296;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l298 = s_i32_0;
                                                    ops::i32_store(vm, 0, l298, 0u32, ops::i32_add(l298, 16i32))?;
                                                    ops::i32_store(vm, 0, l298, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l298, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l298, 12u32, 1i32)?;
                                                    l299 = l298;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l300 = s_i32_0;
                                                    ops::i32_store(vm, 0, l300, 0u32, ops::i32_add(l300, 16i32))?;
                                                    ops::i32_store(vm, 0, l300, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l300, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l300, 12u32, 1i32)?;
                                                    l301 = l300;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l302 = s_i32_0;
                                                    ops::i32_store(vm, 0, l302, 0u32, ops::i32_add(l302, 16i32))?;
                                                    ops::i32_store(vm, 0, l302, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l302, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l302, 12u32, 1i32)?;
                                                    l303 = l302;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l304 = s_i32_0;
                                                    ops::i32_store(vm, 0, l304, 0u32, ops::i32_add(l304, 16i32))?;
                                                    ops::i32_store(vm, 0, l304, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l304, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l304, 12u32, 1i32)?;
                                                    l305 = l304;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l306 = s_i32_0;
                                                    ops::i32_store(vm, 0, l306, 0u32, ops::i32_add(l306, 16i32))?;
                                                    ops::i32_store(vm, 0, l306, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l306, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l306, 12u32, 1i32)?;
                                                    l307 = l306;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l308 = s_i32_0;
                                                    ops::i32_store(vm, 0, l308, 0u32, ops::i32_add(l308, 16i32))?;
                                                    ops::i32_store(vm, 0, l308, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l308, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l308, 12u32, 1i32)?;
                                                    l309 = l308;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l310 = s_i32_0;
                                                    ops::i32_store(vm, 0, l310, 0u32, ops::i32_add(l310, 16i32))?;
                                                    ops::i32_store(vm, 0, l310, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l310, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l310, 12u32, 1i32)?;
                                                    l311 = l310;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l312 = s_i32_0;
                                                    ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
                                                    ops::i32_store(vm, 0, l312, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l312, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
                                                    l313 = l312;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l314 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l314, 0u32, l288)?;
                                                    ops::i32_store8(vm, 0, l314, 1u32, l289)?;
                                                    ops::i32_store8(vm, 0, l314, 2u32, l290)?;
                                                    ops::i32_store8(vm, 0, l314, 3u32, l291)?;
                                                    ops::i32_store8(vm, 0, l314, 4u32, l292)?;
                                                    ops::i32_store8(vm, 0, l314, 5u32, l293)?;
                                                    ops::i32_store(vm, 0, l314, 8u32, l297)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l314, 12u32, l299)?;
                                                    ops::i32_store(vm, 0, l314, 16u32, l301)?;
                                                    ops::i32_store(vm, 0, l314, 20u32, l303)?;
                                                    ops::i32_store(vm, 0, l314, 24u32, l305)?;
                                                    ops::i32_store(vm, 0, l314, 28u32, l307)?;
                                                    ops::i32_store(vm, 0, l314, 32u32, l309)?;
                                                    ops::i32_store(vm, 0, l314, 36u32, l311)?;
                                                    ops::i32_store(vm, 0, l314, 40u32, l313)?;
                                                    l315 = l314;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l316 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l316, 0u32, l287)?;
                                                    ops::i32_store(vm, 0, l316, 4u32, l315)?;
                                                    s_i32_0 = l316;
                                                }
                                            }
                                            l317 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l317, 0u32)?;
                                            'blk_54: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l317, 4u32)?;
                                                    l318 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l318, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l81, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l319 = s_i32_0;
                                            'blk_55: {
                                                if l319 != 0 {
                                                    l320 = l271;
                                                    l321 = 1i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                    'blk_56: {
                                                        if ops::i64_lt_u(l320, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l41, l320, l321, host)?;
                                                            l322 = 1i32;
                                                            l323 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l324 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l324, 0u32, l322)?;
                                                            ops::i32_store8(vm, 0, l324, 1u32, l323)?;
                                                            s_i32_0 = l324;
                                                        } else {
                                                            l325 = 0i32;
                                                            l326 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l327 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l327, 0u32, l325)?;
                                                            ops::i32_store8(vm, 0, l327, 1u32, l326)?;
                                                            s_i32_0 = l327;
                                                        }
                                                    }
                                                    l328 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l328, 0u32)?;
                                                    'blk_57: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l328, 1u32)?;
                                                            l329 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l42, l271, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l271 = ops::i64_add(l271, 1i64);
                                    continue 'blk_49;
                                    break 'blk_49;
                                }
                            }
                        } else {
                        }
                    }
                    'blk_58: {
                        if ops::i64_eq(l28, l8) != 0 {
                            s_i32_0 = ops::i32_eqz(l9);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_59: {
                        if s_i32_0 != 0 {
                            l330 = 0i64;
                            'blk_60: {
                                'blk_61: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l330, l8)) != 0 {
                                        break 'blk_60;
                                    }
                                    l331 = l330;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_62: {
                                        if ops::i64_lt_u(l331, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l332 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l41, l331, host)?;
                                            l333 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l334 = s_i32_0;
                                            ops::i32_store8(vm, 0, l334, 0u32, l332)?;
                                            ops::i32_store8(vm, 0, l334, 1u32, l333)?;
                                            s_i32_0 = l334;
                                        } else {
                                            l335 = 0i32;
                                            l336 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l337 = s_i32_0;
                                            ops::i32_store8(vm, 0, l337, 0u32, l335)?;
                                            ops::i32_store8(vm, 0, l337, 1u32, l336)?;
                                            s_i32_0 = l337;
                                        }
                                    }
                                    l338 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l338, 0u32)?;
                                    'blk_63: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l338, 1u32)?;
                                            l339 = s_i32_0;
                                            s_i32_0 = l339;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l340 = s_i32_0;
                                    'blk_64: {
                                        if ops::i32_eqz(l340) != 0 {
                                            l341 = l330;
                                            l342 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                            'blk_65: {
                                                if ops::i64_lt_u(l341, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l41, l341, l342, host)?;
                                                    l343 = 1i32;
                                                    l344 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l345 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l345, 0u32, l343)?;
                                                    ops::i32_store8(vm, 0, l345, 1u32, l344)?;
                                                    s_i32_0 = l345;
                                                } else {
                                                    l346 = 0i32;
                                                    l347 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l348 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l348, 0u32, l346)?;
                                                    ops::i32_store8(vm, 0, l348, 1u32, l347)?;
                                                    s_i32_0 = l348;
                                                }
                                            }
                                            l349 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l349, 0u32)?;
                                            'blk_66: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l349, 1u32)?;
                                                    l350 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l42, l330, host)?;
                                        } else {
                                        }
                                    }
                                    l330 = ops::i64_add(l330, 1i64);
                                    continue 'blk_61;
                                    break 'blk_61;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, s_i32_1, host)?;
                }
            }
            l28 = ops::i64_add(l28, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l27, host)?;
    l351 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l351);
    }

    #[inline(never)]
    pub fn f_a99c95445b83(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    l1 = 8590029579i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_0a0292073d31(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i64 = 0i64;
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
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
                        if l18 != 0 {
                            s_i32_0 = l19;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            'blk_17: {
                                if ops::i32_eq(l27, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_eq(l20, 263i32);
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
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l34 = ops::i64_add(l22, 1i64);
                            'blk_20: {
                                if ops::i64_ge_u(l34, l9) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l35 = 1114112i64;
                                    l36 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l37 = s_i32_2;
                                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l34, l37, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 261i32);
                                }
                            }
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l26, host)?;
                                    l38 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l38, host)?;
                                    'blk_22: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, l38, host)?;
                                            l39 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                                            l12 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_23: {
                                                if s_i32_0 != 0 {
                                                    l40 = l39;
                                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                    return Ok(l40);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                                                    l41 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                    'blk_25: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
                                                            l42 = 1114112i64;
                                                            l43 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l44 = s_i32_2;
                                                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l41, 0i64, l44, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                                            'blk_26: {
                                                                if ops::i32_eq(s_i32_0, 260i32) != 0 {
                                                                    l45 = 1114112i64;
                                                                    l46 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l47 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                                                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l41, 1i64, l47, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                                                    s_i32_0 = ops::i32_eq(s_i32_0, 261i32);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_27: {
                                                        if s_i32_0 != 0 {
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l11, l41, host)?;
                                                            l18 = 0i32;
                                                            l19 = 0i32;
                                                            l20 = 261i32;
                                                            vm.deduct_1(host)?;
                                                            l21 = 1i32;
                                                            l22 = l34;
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
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_28: {
                        if l13 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_29: {
                                if l15 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eqz(l19);
                                }
                            }
                        }
                    }
                    'blk_30: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            vm.deduct_1(host)?;
                            'blk_31: {
                                if ops::i32_eq(l27, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                                    'blk_32: {
                                        if s_i32_0 != 0 {
                                            'blk_33: {
                                                if ops::i32_eqz(l18) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_34: {
                                                        if ops::i32_eqz(l21) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_35: {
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
                    l48 = s_i32_0;
                    vm.deduct_1(host)?;
                    'blk_36: {
                        if l48 != 0 {
                            'blk_37: {
                                if l15 != 0 {
                                    'blk_38: {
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
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l26, l2, l33, l49, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    l51 = l50;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l51);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_40: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l50, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l11, s_i32_1, host)?;
                                    'blk_41: {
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
                    'blk_42: {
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
            'blk_43: {
                if ops::i32_eq(l27, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 247i32);
                }
            }
            'blk_44: {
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
            'blk_45: {
                if ops::i32_eq(l27, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 250i32);
                }
            }
            'blk_46: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    l14 = 251i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_47: {
                if ops::i32_eq(l27, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    l15 = 1i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l1, l22, l9, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                    'blk_48: {
                        if s_i32_0 != 0 {
                            l53 = l1;
                            l54 = ops::i64_add(l22, 1i64);
                            s_i64_0 = ops::i64_load(vm, 0, l52, 8u32)?;
                            l55 = s_i64_0;
                            'blk_49: {
                                if ops::i64_le_u(l54, l55) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l55, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_50: {
                                if s_i32_0 != 0 {
                                    l56 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l53, l54, l55, host)?;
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
                            'blk_51: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                                    l64 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l11, l64, host)?;
                                } else {
                                }
                            }
                            l16 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                            l20 = s_i32_0;
                            l21 = 1i32;
                            s_i64_0 = ops::i64_load(vm, 0, l52, 8u32)?;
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
            'blk_52: {
                if ops::i32_eq(l27, 260i32) != 0 {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 1i64), l67, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l68 = s_i32_0;
                    l69 = 1114112i64;
                    l70 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_2;
                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 2i64), l71, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l72 = s_i32_0;
                    l73 = 1114112i64;
                    l74 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_2;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 3i64), l75, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l76 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    'blk_53: {
                        if ops::i32_eq(l68, 262i32) != 0 {
                            s_i32_0 = ops::i32_eq(l72, 280i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_54: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l18 = 1i32;
                            'blk_55: {
                                if ops::i32_eq(l68, 640i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_56: {
                                        if ops::i32_eq(l68, 262i32) != 0 {
                                            'blk_57: {
                                                if ops::i32_eq(l72, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_58: {
                                                        if ops::i32_eq(l72, 310i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l76, 640i32);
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
                            'blk_59: {
                                if ops::i32_eqz(l19) != 0 {
                                    s_i32_0 = ops::i32_eq(l68, 262i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_60: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l1, l22, l9, host)?;
                                    l77 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                                    'blk_61: {
                                        if s_i32_0 != 0 {
                                            l78 = l1;
                                            l79 = ops::i64_add(l22, 1i64);
                                            s_i64_0 = ops::i64_load(vm, 0, l77, 8u32)?;
                                            l80 = s_i64_0;
                                            'blk_62: {
                                                if ops::i64_le_u(l79, l80) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l78, 4u32)?;
                                                    s_i32_0 = ops::i64_le_u(l80, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_63: {
                                                if s_i32_0 != 0 {
                                                    l81 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l78, l79, l80, host)?;
                                                    l82 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l83 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l83, 0u32, l81)?;
                                                    ops::i32_store(vm, 0, l83, 4u32, l82)?;
                                                    s_i32_0 = l83;
                                                } else {
                                                    l84 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l85 = s_i32_0;
                                                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                                    l86 = l85;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l87 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l87, 0u32, l84)?;
                                                    ops::i32_store(vm, 0, l87, 4u32, l86)?;
                                                    s_i32_0 = l87;
                                                }
                                            }
                                            l88 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
                                            'blk_64: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                                                    l89 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l11, l89, host)?;
                                                } else {
                                                }
                                            }
                                            l20 = 263i32;
                                            l21 = 1i32;
                                            s_i64_0 = ops::i64_load(vm, 0, l77, 8u32)?;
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
            'blk_65: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_66: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l12, l26, l2, l21, l20, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                    l12 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                    'blk_67: {
                        if s_i32_0 != 0 {
                            l91 = l90;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l91);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                    'blk_68: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l90, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l11, s_i32_1, host)?;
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
            vm.deduct_1(host)?;
            l22 = ops::i64_add(l22, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l92 = l12;
    l93 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l11, host)?;
    l94 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l95 = s_i32_0;
    ops::i32_store(vm, 0, l95, 0u32, l92)?;
    ops::i32_store8(vm, 0, l95, 4u32, l93)?;
    ops::i32_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_26f23d6f279b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    l1 = 8590029592i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_09a63f473da0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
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
                        if l18 != 0 {
                            s_i32_0 = l19;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            'blk_17: {
                                if ops::i32_eq(l27, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_eq(l20, 263i32);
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
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l34 = ops::i64_add(l22, 1i64);
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l12, l26, l1, l34, l9, l2, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l36 = l35;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l36);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l35, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, s_i32_1, host)?;
                                    l18 = 0i32;
                                    l19 = 0i32;
                                    l20 = 261i32;
                                    l21 = 1i32;
                                    l22 = l34;
                                    continue 'blk_4;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_22: {
                        if l13 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_23: {
                                if l15 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eqz(l19);
                                }
                            }
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            'blk_25: {
                                if ops::i32_eq(l27, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            'blk_27: {
                                                if ops::i32_eqz(l18) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_28: {
                                                        if ops::i32_eqz(l21) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_29: {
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
                    l37 = s_i32_0;
                    'blk_30: {
                        if l37 != 0 {
                            'blk_31: {
                                if l15 != 0 {
                                    'blk_32: {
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
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l12, l26, l2, l33, l38, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l40 = l39;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l40);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l39, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, s_i32_1, host)?;
                                    'blk_35: {
                                        if l15 != 0 {
                                            l17 = 1i32;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l20 = s_i32_0;
                                    vm.deduct_1(host)?;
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
                    'blk_36: {
                        if l15 != 0 {
                            l17 = 1i32;
                        } else {
                        }
                    }
                    l20 = l27;
                    l21 = 1i32;
                    vm.deduct_1(host)?;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_37: {
                if ops::i32_eq(l27, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 247i32);
                }
            }
            'blk_38: {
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
            'blk_39: {
                if ops::i32_eq(l27, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l27, 250i32);
                }
            }
            'blk_40: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    l14 = 251i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    l20 = l27;
                    l21 = 1i32;
                    l22 = ops::i64_add(l22, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_41: {
                if ops::i32_eq(l27, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    l15 = 1i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l1, l22, l9, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            l42 = l1;
                            l43 = ops::i64_add(l22, 1i64);
                            s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                            l44 = s_i64_0;
                            'blk_43: {
                                if ops::i64_le_u(l43, l44) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l44, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    l45 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l42, l43, l44, host)?;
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
                            'blk_45: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                                    l53 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, l53, host)?;
                                } else {
                                }
                            }
                            l16 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                            l20 = s_i32_0;
                            l21 = 1i32;
                            s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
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
            'blk_46: {
                if ops::i32_eq(l27, 260i32) != 0 {
                    l54 = 1114112i64;
                    l55 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_2;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 1i64), l56, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l57 = s_i32_0;
                    l58 = 1114112i64;
                    l59 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_2;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 2i64), l60, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l61 = s_i32_0;
                    l62 = 1114112i64;
                    l63 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l64 = s_i32_2;
                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l22, 3i64), l64, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l65 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l26, host)?;
                    'blk_47: {
                        if ops::i32_eq(l57, 262i32) != 0 {
                            s_i32_0 = ops::i32_eq(l61, 280i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_48: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l18 = 1i32;
                            'blk_49: {
                                if ops::i32_eq(l57, 640i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_50: {
                                        if ops::i32_eq(l57, 262i32) != 0 {
                                            'blk_51: {
                                                if ops::i32_eq(l61, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_52: {
                                                        if ops::i32_eq(l61, 310i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l65, 640i32);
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
                            'blk_53: {
                                if ops::i32_eqz(l19) != 0 {
                                    s_i32_0 = ops::i32_eq(l57, 262i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_54: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l1, l22, l9, host)?;
                                    l66 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                                    'blk_55: {
                                        if s_i32_0 != 0 {
                                            l67 = l1;
                                            l68 = ops::i64_add(l22, 1i64);
                                            s_i64_0 = ops::i64_load(vm, 0, l66, 8u32)?;
                                            l69 = s_i64_0;
                                            'blk_56: {
                                                if ops::i64_le_u(l68, l69) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
                                                    s_i32_0 = ops::i64_le_u(l69, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_57: {
                                                if s_i32_0 != 0 {
                                                    l70 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l67, l68, l69, host)?;
                                                    l71 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l72 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l72, 0u32, l70)?;
                                                    ops::i32_store(vm, 0, l72, 4u32, l71)?;
                                                    s_i32_0 = l72;
                                                } else {
                                                    l73 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l74 = s_i32_0;
                                                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                                    l75 = l74;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l76 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l76, 0u32, l73)?;
                                                    ops::i32_store(vm, 0, l76, 4u32, l75)?;
                                                    s_i32_0 = l76;
                                                }
                                            }
                                            l77 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                                            'blk_58: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                                                    l78 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, l78, host)?;
                                                } else {
                                                }
                                            }
                                            l20 = 263i32;
                                            l21 = 1i32;
                                            s_i64_0 = ops::i64_load(vm, 0, l66, 8u32)?;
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
            'blk_59: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_60: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l12, l26, l2, l21, l20, host)?;
                    l79 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                    l12 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_61: {
                        if s_i32_0 != 0 {
                            l80 = l79;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l80);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_62: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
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
            vm.deduct_1(host)?;
            l22 = ops::i64_add(l22, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l81 = l12;
    l82 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l11, host)?;
    l83 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, l81)?;
    ops::i32_store8(vm, 0, l84, 4u32, l82)?;
    ops::i32_store(vm, 0, l84, 8u32, l83)?;
    l85 = l84;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l85);
    }

    #[inline(never)]
    pub fn f_d415b83a9dfc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = l0;
    l8 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, l7)?;
    ops::i32_store8(vm, 0, l11, 4u32, l8)?;
    ops::i32_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    'blk_1: {
        if ops::i64_lt_u(l3, l4) != 0 {
            l13 = 1114112i64;
            l14 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_2;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l2, l3, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 261i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = l12;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = l12;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l17, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l21, 0i64, l24, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 260i32) != 0 {
                    l25 = 1114112i64;
                    l26 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_2;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l21, 1i64, l27, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 261i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l28 = s_i32_0;
    'blk_7: {
        if ops::i32_eqz(l28) != 0 {
            l29 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l31 = s_i32_0;
            vm.memory_copy(0, 0, l31, l29, 12i32, host)?;
            ops::i32_store(vm, 0, l31, 0u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l32);
        } else {
        }
    }
    l33 = l19;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_8a62801780fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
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
    let mut l55: i64 = 0i64;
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
    let mut l121: i32 = 0i32;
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
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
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
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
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
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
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
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = ops::i64_sub(l5, 1i64);
    l9 = 0i32;
    l10 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l4)) != 0 {
                break 'blk_2;
            }
            l11 = l6;
            l12 = l10;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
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
                    l22 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l24 = s_i32_0;
                    l25 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l25, l24) != 0 {
                                break 'blk_6;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 8i32)), 0u32)?;
                            l26 = s_i64_0;
                            'blk_8: {
                                'blk_9: {
                                    if ops::i64_eq(l26, l8) != 0 {
                                        l9 = 1i32;
                                        break 'blk_6;
                                    } else {
                                    }
                                }
                            }
                            l25 = ops::i32_add(l25, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                } else {
                }
            }
            'blk_10: {
                if l9 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l5, host)?;
    l27 = s_i32_0;
    l28 = 0i64;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l28, l5)) != 0 {
                break 'blk_11;
            }
            'blk_13: {
                if ops::i64_lt_u(l28, l4) != 0 {
                    l29 = l6;
                    l30 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l39, host)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_1;
                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l40, host)?;
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, 0i32, l5, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 8i64, host)?;
                    l42 = s_i32_0;
                    l43 = l2;
                    l44 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                    'blk_16: {
                        if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l43, l44, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store(vm, 0, l47, 4u32, l46)?;
                            s_i32_0 = l47;
                        } else {
                            l48 = 0i32;
                            l49 = 0i32;
                            l50 = 0i32;
                            l51 = 0i32;
                            l52 = 0i32;
                            l53 = 0i32;
                            l54 = 0i32;
                            l55 = 0i64;
                            l56 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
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
                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                            l68 = l67;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            l74 = l73;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store8(vm, 0, l75, 0u32, l49)?;
                            ops::i32_store8(vm, 0, l75, 1u32, l50)?;
                            ops::i32_store8(vm, 0, l75, 2u32, l51)?;
                            ops::i32_store8(vm, 0, l75, 3u32, l52)?;
                            ops::i32_store8(vm, 0, l75, 4u32, l53)?;
                            ops::i32_store8(vm, 0, l75, 5u32, l54)?;
                            ops::i32_store(vm, 0, l75, 8u32, l58)?;
                            ops::i32_store(vm, 0, l75, 12u32, l60)?;
                            ops::i32_store(vm, 0, l75, 16u32, l62)?;
                            ops::i32_store(vm, 0, l75, 20u32, l64)?;
                            ops::i32_store(vm, 0, l75, 24u32, l66)?;
                            ops::i32_store(vm, 0, l75, 28u32, l68)?;
                            ops::i32_store(vm, 0, l75, 32u32, l70)?;
                            ops::i32_store(vm, 0, l75, 36u32, l72)?;
                            ops::i32_store(vm, 0, l75, 40u32, l74)?;
                            vm.deduct_1(host)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l48)?;
                            ops::i32_store(vm, 0, l77, 4u32, l76)?;
                            s_i32_0 = l77;
                        }
                    }
                    l78 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            s_i32_0 = l80;
                        }
                    }
                    l81 = s_i32_0;
                    l82 = l2;
                    l83 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                    'blk_18: {
                        if ops::i64_lt_u(l83, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l84 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l82, l83, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store8(vm, 0, l86, 0u32, l84)?;
                            ops::i32_store(vm, 0, l86, 4u32, l85)?;
                            s_i32_0 = l86;
                        } else {
                            l87 = 0i32;
                            l88 = 0i32;
                            l89 = 0i32;
                            l90 = 0i32;
                            l91 = 0i32;
                            l92 = 0i32;
                            l93 = 0i32;
                            l94 = 0i64;
                            l95 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i64_store(vm, 0, l96, 0u32, l94)?;
                            ops::i64_store(vm, 0, l96, 8u32, l95)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            l99 = l98;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            l105 = l104;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            l113 = l112;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l88)?;
                            ops::i32_store8(vm, 0, l114, 1u32, l89)?;
                            ops::i32_store8(vm, 0, l114, 2u32, l90)?;
                            ops::i32_store8(vm, 0, l114, 3u32, l91)?;
                            ops::i32_store8(vm, 0, l114, 4u32, l92)?;
                            ops::i32_store8(vm, 0, l114, 5u32, l93)?;
                            ops::i32_store(vm, 0, l114, 8u32, l97)?;
                            ops::i32_store(vm, 0, l114, 12u32, l99)?;
                            ops::i32_store(vm, 0, l114, 16u32, l101)?;
                            ops::i32_store(vm, 0, l114, 20u32, l103)?;
                            ops::i32_store(vm, 0, l114, 24u32, l105)?;
                            ops::i32_store(vm, 0, l114, 28u32, l107)?;
                            ops::i32_store(vm, 0, l114, 32u32, l109)?;
                            ops::i32_store(vm, 0, l114, 36u32, l111)?;
                            ops::i32_store(vm, 0, l114, 40u32, l113)?;
                            l115 = l114;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store8(vm, 0, l116, 0u32, l87)?;
                            ops::i32_store(vm, 0, l116, 4u32, l115)?;
                            s_i32_0 = l116;
                        }
                    }
                    l117 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l117, 0u32)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
                            l118 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l118, 32u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            s_i32_0 = l119;
                        }
                    }
                    l120 = s_i32_0;
                    l121 = l6;
                    l122 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l121, 4u32)?;
                    'blk_20: {
                        if ops::i64_lt_u(l122, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l123 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l121, l122, host)?;
                            l124 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                            ops::i32_store(vm, 0, l125, 4u32, l124)?;
                            s_i32_0 = l125;
                        } else {
                            l126 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l127 = s_i32_0;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            l128 = l127;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store8(vm, 0, l129, 0u32, l126)?;
                            ops::i32_store(vm, 0, l129, 4u32, l128)?;
                            s_i32_0 = l129;
                        }
                    }
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
                            l131 = s_i32_0;
                            l132 = l131;
                            s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                            l133 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
                            l134 = s_i32_0;
                            l135 = 0i32;
                            'blk_22: {
                                'blk_23: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l135, l134) != 0 {
                                        break 'blk_22;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l133, ops::i32_mul(l135, 8i32)), 0u32)?;
                                    l136 = s_i64_0;
                                    'blk_24: {
                                        s_i32_0 = dispatch.call_p_i32_i64_i64_i32_i32_i64_ret_i32(vm, c_map, 8usize, l2, l4, l28, l81, l120, l136, host)?;
                                        'blk_25: {
                                            if s_i32_0 != 0 {
                                                l137 = l136;
                                                l138 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                'blk_26: {
                                                    if ops::i64_lt_u(l137, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l41, l137, l138, host)?;
                                                        l139 = 1i32;
                                                        l140 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l141 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l141, 0u32, l139)?;
                                                        ops::i32_store8(vm, 0, l141, 1u32, l140)?;
                                                        s_i32_0 = l141;
                                                    } else {
                                                        l142 = 0i32;
                                                        l143 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l144 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l144, 0u32, l142)?;
                                                        ops::i32_store8(vm, 0, l144, 1u32, l143)?;
                                                        s_i32_0 = l144;
                                                    }
                                                }
                                                l145 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l145, 0u32)?;
                                                'blk_27: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l145, 1u32)?;
                                                        l146 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l42, l136, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l135 = ops::i32_add(l135, 1i32);
                                    continue 'blk_23;
                                    break 'blk_23;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l147 = l4;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l147, l28)) != 0 {
                                        break 'blk_29;
                                    }
                                    l148 = l147;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_31: {
                                        if ops::i64_lt_u(l148, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l149 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l41, l148, host)?;
                                            l150 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l151 = s_i32_0;
                                            ops::i32_store8(vm, 0, l151, 0u32, l149)?;
                                            ops::i32_store8(vm, 0, l151, 1u32, l150)?;
                                            s_i32_0 = l151;
                                        } else {
                                            l152 = 0i32;
                                            l153 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l154 = s_i32_0;
                                            ops::i32_store8(vm, 0, l154, 0u32, l152)?;
                                            ops::i32_store8(vm, 0, l154, 1u32, l153)?;
                                            s_i32_0 = l154;
                                        }
                                    }
                                    l155 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
                                    'blk_32: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 1u32)?;
                                            l156 = s_i32_0;
                                            s_i32_0 = l156;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l157 = s_i32_0;
                                    'blk_33: {
                                        if ops::i32_eqz(l157) != 0 {
                                            l158 = l2;
                                            l159 = l147;
                                            s_i32_1 = ops::i32_load(vm, 0, l158, 4u32)?;
                                            'blk_34: {
                                                if ops::i64_lt_u(l159, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l160 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l158, l159, host)?;
                                                    l161 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l162 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l162, 0u32, l160)?;
                                                    ops::i32_store(vm, 0, l162, 4u32, l161)?;
                                                    s_i32_0 = l162;
                                                } else {
                                                    l163 = 0i32;
                                                    l164 = 0i32;
                                                    l165 = 0i32;
                                                    l166 = 0i32;
                                                    l167 = 0i32;
                                                    l168 = 0i32;
                                                    l169 = 0i32;
                                                    l170 = 0i64;
                                                    l171 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l172 = s_i32_0;
                                                    ops::i64_store(vm, 0, l172, 0u32, l170)?;
                                                    ops::i64_store(vm, 0, l172, 8u32, l171)?;
                                                    l173 = l172;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l174 = s_i32_0;
                                                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                                    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                                    l175 = l174;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l176 = s_i32_0;
                                                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                                                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                                                    l177 = l176;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l178 = s_i32_0;
                                                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                                    l179 = l178;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l180 = s_i32_0;
                                                    ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                                                    ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                                                    l181 = l180;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l182 = s_i32_0;
                                                    ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                                                    ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                                                    l183 = l182;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l184 = s_i32_0;
                                                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                                    l185 = l184;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l186 = s_i32_0;
                                                    ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                                                    ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                                                    l187 = l186;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l188 = s_i32_0;
                                                    ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                                    ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                                    l189 = l188;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l190 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l190, 0u32, l164)?;
                                                    ops::i32_store8(vm, 0, l190, 1u32, l165)?;
                                                    ops::i32_store8(vm, 0, l190, 2u32, l166)?;
                                                    ops::i32_store8(vm, 0, l190, 3u32, l167)?;
                                                    ops::i32_store8(vm, 0, l190, 4u32, l168)?;
                                                    ops::i32_store8(vm, 0, l190, 5u32, l169)?;
                                                    ops::i32_store(vm, 0, l190, 8u32, l173)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l190, 12u32, l175)?;
                                                    ops::i32_store(vm, 0, l190, 16u32, l177)?;
                                                    ops::i32_store(vm, 0, l190, 20u32, l179)?;
                                                    ops::i32_store(vm, 0, l190, 24u32, l181)?;
                                                    ops::i32_store(vm, 0, l190, 28u32, l183)?;
                                                    ops::i32_store(vm, 0, l190, 32u32, l185)?;
                                                    ops::i32_store(vm, 0, l190, 36u32, l187)?;
                                                    ops::i32_store(vm, 0, l190, 40u32, l189)?;
                                                    l191 = l190;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l192 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l192, 0u32, l163)?;
                                                    ops::i32_store(vm, 0, l192, 4u32, l191)?;
                                                    s_i32_0 = l192;
                                                }
                                            }
                                            l193 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l193, 0u32)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l193, 4u32)?;
                                                    l194 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l194, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l81, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l195 = s_i32_0;
                                            'blk_36: {
                                                if l195 != 0 {
                                                    l196 = l147;
                                                    l197 = 1i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                    'blk_37: {
                                                        if ops::i64_lt_u(l196, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l41, l196, l197, host)?;
                                                            l198 = 1i32;
                                                            l199 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l200 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l200, 0u32, l198)?;
                                                            ops::i32_store8(vm, 0, l200, 1u32, l199)?;
                                                            s_i32_0 = l200;
                                                        } else {
                                                            l201 = 0i32;
                                                            l202 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l203 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l203, 0u32, l201)?;
                                                            ops::i32_store8(vm, 0, l203, 1u32, l202)?;
                                                            s_i32_0 = l203;
                                                        }
                                                    }
                                                    l204 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l204, 0u32)?;
                                                    'blk_38: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l204, 1u32)?;
                                                            l205 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l42, l147, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l147 = ops::i64_add(l147, 1i64);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                        } else {
                        }
                    }
                    'blk_39: {
                        if ops::i64_eq(l28, l8) != 0 {
                            s_i32_0 = ops::i32_eqz(l9);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l206 = 0i64;
                            'blk_41: {
                                'blk_42: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l206, l8)) != 0 {
                                        break 'blk_41;
                                    }
                                    l207 = l206;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_43: {
                                        if ops::i64_lt_u(l207, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l208 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l41, l207, host)?;
                                            l209 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l210 = s_i32_0;
                                            ops::i32_store8(vm, 0, l210, 0u32, l208)?;
                                            ops::i32_store8(vm, 0, l210, 1u32, l209)?;
                                            s_i32_0 = l210;
                                        } else {
                                            l211 = 0i32;
                                            l212 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l213 = s_i32_0;
                                            ops::i32_store8(vm, 0, l213, 0u32, l211)?;
                                            ops::i32_store8(vm, 0, l213, 1u32, l212)?;
                                            s_i32_0 = l213;
                                        }
                                    }
                                    l214 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l214, 0u32)?;
                                    'blk_44: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l214, 1u32)?;
                                            l215 = s_i32_0;
                                            s_i32_0 = l215;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l216 = s_i32_0;
                                    'blk_45: {
                                        if ops::i32_eqz(l216) != 0 {
                                            l217 = l206;
                                            l218 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                            'blk_46: {
                                                if ops::i64_lt_u(l217, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l41, l217, l218, host)?;
                                                    l219 = 1i32;
                                                    l220 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l221 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l221, 0u32, l219)?;
                                                    ops::i32_store8(vm, 0, l221, 1u32, l220)?;
                                                    s_i32_0 = l221;
                                                } else {
                                                    l222 = 0i32;
                                                    l223 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l224 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l224, 0u32, l222)?;
                                                    ops::i32_store8(vm, 0, l224, 1u32, l223)?;
                                                    s_i32_0 = l224;
                                                }
                                            }
                                            l225 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l225, 0u32)?;
                                            'blk_47: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l225, 1u32)?;
                                                    l226 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l42, l206, host)?;
                                        } else {
                                        }
                                    }
                                    l206 = ops::i64_add(l206, 1i64);
                                    continue 'blk_42;
                                    break 'blk_42;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, s_i32_1, host)?;
                }
            }
            l28 = ops::i64_add(l28, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l27, host)?;
    l227 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l227);
    }

    #[inline(never)]
    pub fn f_8be4e1075a4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
            l6 = l0;
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i32;
                    l13 = 0i32;
                    l14 = 0i32;
                    l15 = 0i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 0i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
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
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l12)?;
                    ops::i32_store8(vm, 0, l38, 1u32, l13)?;
                    ops::i32_store8(vm, 0, l38, 2u32, l14)?;
                    ops::i32_store8(vm, 0, l38, 3u32, l15)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l38, 5u32, l17)?;
                    ops::i32_store(vm, 0, l38, 8u32, l21)?;
                    ops::i32_store(vm, 0, l38, 12u32, l23)?;
                    ops::i32_store(vm, 0, l38, 16u32, l25)?;
                    ops::i32_store(vm, 0, l38, 20u32, l27)?;
                    ops::i32_store(vm, 0, l38, 24u32, l29)?;
                    ops::i32_store(vm, 0, l38, 28u32, l31)?;
                    ops::i32_store(vm, 0, l38, 32u32, l33)?;
                    ops::i32_store(vm, 0, l38, 36u32, l35)?;
                    ops::i32_store(vm, 0, l38, 40u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l11)?;
                    ops::i32_store(vm, 0, l40, 4u32, l39)?;
                    s_i32_0 = l40;
                }
            }
            vm.deduct_1(host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l42 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l42, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l43 = s_i32_0;
            'blk_5: {
                if l43 != 0 {
                    l44 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l44);
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l45 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_4aefb03ad076(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i64_lt_u(l5, l2) != 0 {
            l7 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l7);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_eq(l5, l2) != 0 {
            l8 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    l10 = l5;
    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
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
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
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
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 36u32, l38)?;
            ops::i32_store(vm, 0, l41, 40u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l14)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            s_i32_0 = l43;
        }
    }
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 12u32)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            s_i32_0 = l46;
        }
    }
    l47 = s_i32_0;
    l48 = l0;
    l49 = l5;
    s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
    'blk_5: {
        if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l48, l49, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l50)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            s_i32_0 = l52;
        } else {
            l53 = 0i32;
            l54 = 0i32;
            l55 = 0i32;
            l56 = 0i32;
            l57 = 0i32;
            l58 = 0i32;
            l59 = 0i32;
            l60 = 0i64;
            l61 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l54)?;
            ops::i32_store8(vm, 0, l80, 1u32, l55)?;
            ops::i32_store8(vm, 0, l80, 2u32, l56)?;
            ops::i32_store8(vm, 0, l80, 3u32, l57)?;
            ops::i32_store8(vm, 0, l80, 4u32, l58)?;
            ops::i32_store8(vm, 0, l80, 5u32, l59)?;
            ops::i32_store(vm, 0, l80, 8u32, l63)?;
            ops::i32_store(vm, 0, l80, 12u32, l65)?;
            ops::i32_store(vm, 0, l80, 16u32, l67)?;
            ops::i32_store(vm, 0, l80, 20u32, l69)?;
            ops::i32_store(vm, 0, l80, 24u32, l71)?;
            ops::i32_store(vm, 0, l80, 28u32, l73)?;
            ops::i32_store(vm, 0, l80, 32u32, l75)?;
            ops::i32_store(vm, 0, l80, 36u32, l77)?;
            ops::i32_store(vm, 0, l80, 40u32, l79)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l53)?;
            ops::i32_store(vm, 0, l82, 4u32, l81)?;
            s_i32_0 = l82;
        }
    }
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l84, 28u32)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_0 = l85;
        }
    }
    l86 = s_i32_0;
    l87 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
    l89 = s_i32_0;
    l90 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l90, l89) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l88, ops::i32_mul(l90, 4i32)), 0u32)?;
            l91 = s_i32_0;
            'blk_9: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l86, l91, host)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l92 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l6)?;
                        return Ok(l92);
                    } else {
                    }
                }
            }
            l90 = ops::i32_add(l90, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l93 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l93);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l47, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l94 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l94);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, l1, l2, l47, host)?;
    l95 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_86c19fc6619d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    l1 = 8590029659i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_3b39de3cbdcc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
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
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    l7 = 0i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l6 = l9;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l6 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    l12 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_4: {
                        if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l13 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
                            l14 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l15 = s_i32_0;
                            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                            ops::i32_store(vm, 0, l15, 4u32, l14)?;
                            s_i32_0 = l15;
                        } else {
                            l16 = 0i32;
                            l17 = 0i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            s_i32_0 = l21;
                        }
                    }
                    l22 = s_i32_0;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                        } else {
                            s_i32_0 = l26;
                        }
                    }
                    l6 = s_i32_0;
                } else {
                }
            }
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 12u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            l27 = 0i64;
            l28 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l29, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l30 = s_i32_0;
            l31 = l30;
            l32 = l30;
            l33 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l32)?;
            ops::i32_store8(vm, 0, l36, 4u32, l33)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l31)?;
            ops::i32_store(vm, 0, l39, 4u32, l37)?;
            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l40);
        } else {
        }
    }
    l41 = 1116720i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l43, 1i32, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l45 = s_i32_0;
            l46 = l45;
            l47 = l45;
            l48 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l47)?;
            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
            ops::i32_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            l52 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l46)?;
            ops::i32_store(vm, 0, l53, 4u32, l51)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l54);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l55 = 8589993123i64;
            l56 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_1;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l57, host)?;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l58 = 1116720i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l61 = s_i32_2;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_3;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, l60, l61, l62, host)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l65 = s_i32_0;
                    l66 = l65;
                    l67 = l65;
                    l68 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l67)?;
                    ops::i32_store8(vm, 0, l70, 4u32, l68)?;
                    ops::i32_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    l72 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, l66)?;
                    ops::i32_store(vm, 0, l73, 4u32, l71)?;
                    ops::i32_store8(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l74);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l64, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, l2, host)?;
                    l75 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l75, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                    l76 = s_i32_0;
                    l77 = l76;
                    l78 = l75;
                    l79 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l80 = s_i32_0;
                    vm.memory_copy(0, 0, l80, l78, 12i32, host)?;
                    ops::i32_store(vm, 0, l80, 0u32, l79)?;
                    l81 = l80;
                    l82 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, l77)?;
                    ops::i32_store(vm, 0, l83, 4u32, l81)?;
                    ops::i32_store8(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l84);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 11usize, host)?;
    l85 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l85, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l85, host)?;
            l86 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l86, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
            vm.deduct_1(host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                    l87 = s_i32_0;
                    l88 = 1116720i64;
                    l89 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l90 = s_i32_1;
                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l91 = s_i32_2;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l92 = s_i32_3;
                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l87, l90, l91, l92, host)?;
                    l93 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l93, 0u32)?;
                    l94 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l87, host)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l93, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                            l95 = s_i32_0;
                            l96 = l95;
                            l97 = l95;
                            l98 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l94, 12u32)?;
                            l99 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, l97)?;
                            ops::i32_store8(vm, 0, l100, 4u32, l98)?;
                            ops::i32_store(vm, 0, l100, 8u32, l99)?;
                            l101 = l100;
                            l102 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l103 = s_i32_0;
                            ops::i32_store(vm, 0, l103, 0u32, l96)?;
                            ops::i32_store(vm, 0, l103, 4u32, l101)?;
                            ops::i32_store8(vm, 0, l103, 8u32, l102)?;
                            l104 = l103;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l104);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l93, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l94, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, l2, host)?;
                            l105 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l105, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                            l106 = s_i32_0;
                            l107 = l106;
                            l108 = l105;
                            l109 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l110 = s_i32_0;
                            vm.memory_copy(0, 0, l110, l108, 12i32, host)?;
                            ops::i32_store(vm, 0, l110, 0u32, l109)?;
                            l111 = l110;
                            l112 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store(vm, 0, l113, 0u32, l107)?;
                            ops::i32_store(vm, 0, l113, 4u32, l111)?;
                            ops::i32_store8(vm, 0, l113, 8u32, l112)?;
                            l114 = l113;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l114);
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
    l115 = s_i32_0;
    l116 = l115;
    l117 = l115;
    l118 = 1i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l119 = s_i32_0;
    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
    l120 = l119;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l121 = s_i32_0;
    ops::i32_store(vm, 0, l121, 0u32, l117)?;
    ops::i32_store8(vm, 0, l121, 4u32, l118)?;
    ops::i32_store(vm, 0, l121, 8u32, l120)?;
    l122 = l121;
    l123 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l124 = s_i32_0;
    ops::i32_store(vm, 0, l124, 0u32, l116)?;
    ops::i32_store(vm, 0, l124, 4u32, l122)?;
    ops::i32_store8(vm, 0, l124, 8u32, l123)?;
    l125 = l124;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l125);
    }

}
