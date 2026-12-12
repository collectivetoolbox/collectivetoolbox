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

//! Generated native Rust WebAssembly substitute chunk `85899_92792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_75211c6e257e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    return Ok(());
    }

    #[inline(never)]
    pub fn f_5da02dfc3ba7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            l5 = l0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l10, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l9)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_9035b3351932(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l6 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l0;
            l9 = l1;
            l10 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        } else {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_d6cc1d5589e7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    l4 = l2;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l3;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l3, host)?;
            l10 = s_i32_0;
            l11 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    l12 = l11;
                    l13 = l3;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l14 = l10;
                    l15 = l1;
                    l16 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l18, 16u32, l17)?;
                    l19 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l14, l19, host)?;
                    l20 = l11;
                    l21 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l20, l21, host)?;
                    l11 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l10, host)?;
            l22 = s_i32_0;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l23 = s_i32_0;
    l24 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l25 = l24;
            l26 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l25, l26, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l27 = l3;
            l28 = l24;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l27, l28, host)?;
            l29 = s_i64_0;
            l30 = l29;
            l31 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l30, l31, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l32 = l23;
                    l33 = l1;
                    l34 = l24;
                    l35 = l3;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l33, l34, l35, host)?;
                    l36 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l32, l36, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l23, host)?;
                    l37 = s_i32_0;
                    return Ok(l37);
                } else {
                }
            }
            l38 = l29;
            l39 = l2;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l38, l39, host)?;
            l40 = s_i64_0;
            l41 = 0i32;
            l42 = 0i64;
            l43 = 0i64;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l41, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l44 = l43;
                            l45 = l40;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l44, l45, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_8;
                    }
                    l46 = l24;
                    l47 = l43;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l46, l47, host)?;
                    l48 = s_i64_0;
                    l49 = l1;
                    l50 = l48;
                    l51 = l48;
                    l52 = l2;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l51, l52, host)?;
                    l53 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l49, l50, l53, host)?;
                    l54 = s_i32_0;
                    l55 = l0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l54, l55, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l41 = 1i32;
                            l42 = l43;
                        } else {
                            l56 = l43;
                            l57 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l56, l57, host)?;
                            l43 = s_i64_0;
                        }
                    }
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            'blk_12: {
                if l41 != 0 {
                    l58 = l23;
                    l59 = l1;
                    l60 = l24;
                    l61 = l24;
                    l62 = l42;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l61, l62, host)?;
                    l63 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l59, l60, l63, host)?;
                    l64 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l58, l64, host)?;
                    l65 = l24;
                    l66 = l42;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l65, l66, host)?;
                    l67 = s_i64_0;
                    l68 = l2;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l67, l68, host)?;
                    l24 = s_i64_0;
                } else {
                    l69 = l23;
                    l70 = l1;
                    l71 = l24;
                    l72 = l3;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l70, l71, l72, host)?;
                    l73 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l69, l73, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l23, host)?;
                    l74 = s_i32_0;
                    return Ok(l74);
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l75 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l75, l77, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l23, host)?;
    l78 = s_i32_0;
    return Ok(l78);
    }

    #[inline(never)]
    pub fn f_4c2feb8f489f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = l2;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l7 = s_i64_0;
    l9 = l2;
    l10 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l9, l10, host)?;
    l11 = s_i64_0;
    l12 = l7;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, l12, host)?;
    l8 = s_i64_0;
    l13 = l1;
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
                l18 = l8;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l17, host)?;
                l19 = s_i64_0;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l18, l19, host)?;
                l8 = s_i64_0;
            }
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l8, host)?;
    l20 = s_i32_0;
    l21 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l22 = l21;
            l23 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l22, l23, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l24 = l21;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l24, l25, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l26 = l20;
                    l27 = l0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, l27, host)?;
                } else {
                }
            }
            l28 = l20;
            l29 = l1;
            l30 = l21;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l29, l30, host)?;
            l31 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l28, l31, host)?;
            l32 = l21;
            l33 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l32, l33, host)?;
            l21 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l20, host)?;
    l34 = s_i32_0;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_d7bd38c49ec7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 195i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = l2;
            l6 = 127i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = l2;
                    l8 = 190i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_7f33aae77021(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l4 = l1;
    l5 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l5, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l6 = l3;
            l7 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l8 = l0;
                    l9 = l3;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
                    l11 = s_i32_0;
                    l12 = 204i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l13 = l3;
            l14 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l13, l14, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l15 = l1;
    l16 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l15, l16, host)?;
    l17 = s_i64_0;
    l18 = l3;
    l19 = l17;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            l20 = l19;
            l21 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l20, l21, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l22 = l18;
                    l23 = l3;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l22, l23, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            l24 = l0;
            l25 = l19;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l24, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l26, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l18 = l19;
                } else {
                    l27 = l19;
                    l28 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l27, l28, host)?;
                    l19 = s_i64_0;
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l29 = l3;
    l30 = l18;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l29, l30, host)?;
    l31 = s_i64_0;
    l32 = 0i64;
    l33 = l31;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l33, l34, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l35 = l0;
            l36 = l3;
            l37 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l36, l37, host)?;
            l38 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l35, l38, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l39, host)?;
            l40 = s_i32_0;
            l41 = 195i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l40, l41, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l42 = l32;
                    l43 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l42, l43, host)?;
                    l32 = s_i64_0;
                } else {
                }
            }
            l44 = l31;
            l45 = 1i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l44, l45, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l46 = l0;
                    l47 = l3;
                    l48 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l47, l48, host)?;
                    l49 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l46, l49, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l50, host)?;
                    l51 = s_i32_0;
                    l52 = 195i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l51, l52, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l53 = l32;
                    l54 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l53, l54, host)?;
                    l32 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    l55 = l31;
    l56 = 2i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 12usize, l55, l56, host)?;
    l57 = s_i64_0;
    l58 = 3i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l57, l58, host)?;
    l59 = s_i64_0;
    l60 = l32;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l59, l60, host)?;
    l61 = s_i64_0;
    l64 = l18;
    l65 = l17;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l64, l65, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l66 = 21i64;
            l67 = l61;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l66, l67, host)?;
            l62 = s_i64_0;
            l63 = 1i32;
        } else {
            l68 = 0i64;
            l69 = l17;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    l70 = l69;
                    l71 = l18;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l70, l71, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_13;
                    }
                    l72 = l68;
                    l73 = l0;
                    l74 = l69;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l73, l74, host)?;
                    l75 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l75, host)?;
                    l76 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l72, l76, host)?;
                    l68 = s_i64_0;
                    l77 = l69;
                    l78 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l77, l78, host)?;
                    l69 = s_i64_0;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            l79 = 37i64;
            l80 = l68;
            l81 = l61;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l80, l81, host)?;
            l82 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l79, l82, host)?;
            l62 = s_i64_0;
            l63 = 1i32;
        }
    }
    l83 = l3;
    l84 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l83, l84, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l85 = l3;
            l86 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l85, l86, host)?;
        } else {
            s_i64_0 = l2;
        }
    }
    l87 = s_i64_0;
    l88 = l87;
    'blk_16: {
        if ops::i32_eqz(l63) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l89 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i64_store(vm, 0, l90, 0u32, l88)?;
    ops::i64_store(vm, 0, l90, 8u32, l89)?;
    l91 = l90;
    return Ok(l91);
    }

    #[inline(never)]
    pub fn f_2ceabe230da9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l2;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            l12 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = l2;
                    l14 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l13, l14, host)?;
                    l15 = s_i64_0;
                    l16 = l15;
                    l17 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l16, l17, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l18 = l3;
                            l19 = l8;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l19, host)?;
                            l20 = s_i64_0;
                            l21 = l0;
                            l22 = l15;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l21, l22, host)?;
                            l23 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l23, host)?;
                            l24 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l20, l24, host)?;
                            l25 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l18, l25, host)?;
                            l3 = s_i64_0;
                            l26 = l2;
                            l27 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l26, l27, host)?;
                            l2 = s_i64_0;
                        } else {
                            l28 = l3;
                            l29 = l8;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l29, host)?;
                            l30 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l28, l30, host)?;
                            l3 = s_i64_0;
                            l2 = l1;
                        }
                    }
                } else {
                    l31 = l10;
                    l32 = 203i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l31, l32, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l33 = l0;
                            l34 = l2;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l33, l34, host)?;
                            l35 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l35, 0u32)?;
                            l2 = s_i64_0;
                            l36 = l3;
                            s_i64_0 = ops::i64_load(vm, 0, l35, 8u32)?;
                            l37 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l36, l37, host)?;
                            l3 = s_i64_0;
                        } else {
                            l38 = l3;
                            l39 = l8;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l39, host)?;
                            l40 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l38, l40, host)?;
                            l3 = s_i64_0;
                            l41 = l2;
                            l42 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l41, l42, host)?;
                            l2 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l43 = l3;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_339514fd3c2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            l12 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = l3;
                    l14 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l13, l14, host)?;
                    l15 = s_i64_0;
                    l16 = l15;
                    l17 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l16, l17, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l18 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                            l20 = l19;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
                            ops::i32_store(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store8(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            return Ok(l23);
                        } else {
                        }
                    }
                    l24 = l0;
                    l25 = l15;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l24, l25, host)?;
                    l26 = s_i32_0;
                    l27 = l2;
                    l28 = l26;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l27, l28, host)?;
                    l29 = l3;
                    l30 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l29, l30, host)?;
                    l3 = s_i64_0;
                } else {
                    l31 = l10;
                    l32 = 203i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l31, l32, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l33 = l10;
                            l34 = 204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l35 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                            l37 = l36;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l35)?;
                            ops::i32_store(vm, 0, l39, 4u32, l37)?;
                            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
                            l40 = l39;
                            return Ok(l40);
                        } else {
                            l41 = l2;
                            l42 = l8;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l41, l42, host)?;
                            l43 = l3;
                            l44 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l43, l44, host)?;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l45 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l46 = s_i32_0;
    l47 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
    l48 = s_i32_0;
    ops::i32_store8(vm, 0, l48, 0u32, l45)?;
    ops::i32_store(vm, 0, l48, 4u32, l46)?;
    ops::i32_store8(vm, 0, l48, 8u32, l47)?;
    l49 = l48;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_393cddf89b3f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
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
                l7 = l6;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
                l8 = s_i32_0;
                l9 = l8;
                l10 = 255i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l11 = l8;
                        l12 = 203i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l13 = l8;
                                l14 = 204i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l15 = l1;
                        l16 = 255i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
                        l17 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l15, l17, host)?;
                    } else {
                    }
                }
                l18 = l1;
                l19 = l6;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l19, host)?;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_caa684e787f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            l12 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = l3;
                    l14 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l13, l14, host)?;
                    l15 = s_i64_0;
                    l16 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l15, l16, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l17 = l3;
                            l18 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, l18, host)?;
                        } else {
                            s_i64_0 = l1;
                        }
                    }
                    l19 = s_i64_0;
                    l20 = l2;
                    l21 = l0;
                    l22 = l3;
                    l23 = l19;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l21, l22, l23, host)?;
                    l24 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, l24, host)?;
                    l3 = l19;
                } else {
                    l25 = l10;
                    l26 = 203i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l27 = l0;
                            l28 = l3;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l27, l28, host)?;
                            l29 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l29, 0u32)?;
                            l30 = s_i64_0;
                            l31 = l2;
                            l32 = l0;
                            l33 = l3;
                            l34 = l30;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l32, l33, l34, host)?;
                            l35 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l31, l35, host)?;
                            l3 = l30;
                        } else {
                            l36 = l2;
                            l37 = l8;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 20i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l38, 16u32, l37)?;
                            l39 = l38;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l36, l39, host)?;
                            l40 = l3;
                            l41 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l40, l41, host)?;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l2, host)?;
    l42 = s_i32_0;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_02e645d39828(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 0i64;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l5 = l4;
            l6 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l7 = l3;
            l8 = l0;
            l9 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l8, l9, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
            l10 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l7, l10, host)?;
            l3 = s_i64_0;
            l11 = l4;
            l12 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, l12, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l3, host)?;
    l13 = s_i32_0;
    l14 = l1;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l15 = l14;
            l16 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l15, l16, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l17 = l13;
            l18 = l0;
            l19 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
            l20 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l17, l20, host)?;
            l21 = l14;
            l22 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, l22, host)?;
            l14 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
    l23 = s_i32_0;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_807cbdd2f62d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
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
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l3, host)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l5, host)?;
    l7 = s_i64_0;
    l8 = l6;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = l5;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l11 = s_i32_0;
    l12 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l13 = l12;
            l14 = l7;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l15 = l7;
            l16 = l12;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l15, l16, host)?;
            l17 = s_i64_0;
            l18 = l17;
            l19 = l6;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l20 = l11;
                    l21 = l5;
                    l22 = l12;
                    l23 = l7;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l21, l22, l23, host)?;
                    l24 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, l24, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
                    l25 = s_i32_0;
                    return Ok(l25);
                } else {
                }
            }
            l26 = l17;
            l27 = l6;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l26, l27, host)?;
            l28 = s_i64_0;
            l29 = 0i32;
            l30 = 0i64;
            l31 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l29, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l32 = l31;
                            l33 = l28;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l32, l33, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l34 = l12;
                    l35 = l31;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l34, l35, host)?;
                    l36 = s_i64_0;
                    l37 = l5;
                    l38 = l36;
                    l39 = l36;
                    l40 = l6;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l39, l40, host)?;
                    l41 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l37, l38, l41, host)?;
                    l42 = s_i32_0;
                    l43 = l3;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l43, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l29 = 1i32;
                            l30 = l31;
                        } else {
                            l44 = l31;
                            l45 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l44, l45, host)?;
                            l31 = s_i64_0;
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_9: {
                if l29 != 0 {
                    l46 = l11;
                    l47 = l5;
                    l48 = l12;
                    l49 = l12;
                    l50 = l30;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l49, l50, host)?;
                    l51 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l47, l48, l51, host)?;
                    l52 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l46, l52, host)?;
                    l53 = l12;
                    l54 = l30;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l53, l54, host)?;
                    l55 = s_i64_0;
                    l56 = l6;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l55, l56, host)?;
                    l12 = s_i64_0;
                } else {
                    l57 = l11;
                    l58 = l5;
                    l59 = l12;
                    l60 = l7;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l58, l59, l60, host)?;
                    l61 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l57, l61, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
                    l62 = s_i32_0;
                    return Ok(l62);
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l63 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    l65 = l64;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l63, l65, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
    l66 = s_i32_0;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_a59e866643ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l3 = s_i32_0;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_00f1879de3d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l47: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 1114111i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            l9 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            l11 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                } else {
                    s_i32_0 = l11;
                }
            }
            l12 = s_i32_0;
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l14)?;
            l16 = l15;
            l17 = 0i64;
            l18 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l8)?;
            ops::i32_store(vm, 0, l21, 4u32, l12)?;
            ops::i32_store(vm, 0, l21, 8u32, l13)?;
            ops::i32_store(vm, 0, l21, 12u32, l16)?;
            ops::i32_store(vm, 0, l21, 16u32, l20)?;
            s_i32_0 = l21;
        } else {
            l22 = l2;
            l23 = 2228223i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, l26, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l27 = l2;
                    l28 = 1114112i64;
                    l29 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l27, l31, host)?;
                    l32 = s_i32_0;
                    l33 = 0i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                        } else {
                            s_i32_0 = l36;
                        }
                    }
                    l37 = s_i32_0;
                    l38 = 1i32;
                    l39 = 0i32;
                    l40 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l40, host)?;
                    l41 = s_i32_0;
                    l42 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                        } else {
                            s_i32_0 = l42;
                        }
                    }
                    l43 = s_i32_0;
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l44)?;
                    l46 = l45;
                    l47 = 0i64;
                    l48 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l38)?;
                    ops::i32_store(vm, 0, l51, 4u32, l39)?;
                    ops::i32_store(vm, 0, l51, 8u32, l43)?;
                    ops::i32_store(vm, 0, l51, 12u32, l46)?;
                    ops::i32_store(vm, 0, l51, 16u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = l2;
                    l53 = 3342335i64;
                    l54 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l52, l56, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l57 = l2;
                            l58 = 2228224i64;
                            l59 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                            l61 = l60;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l57, l61, host)?;
                            l62 = s_i32_0;
                            l63 = 0i64;
                            l64 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i64_store(vm, 0, l65, 0u32, l63)?;
                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                } else {
                                    s_i32_0 = l66;
                                }
                            }
                            l67 = s_i32_0;
                            l68 = 2i32;
                            l69 = 0i32;
                            l70 = 0i32;
                            l71 = l67;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l71, host)?;
                            l72 = s_i32_0;
                            l73 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                                } else {
                                    s_i32_0 = l73;
                                }
                            }
                            l74 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, l74)?;
                            l76 = l75;
                            l77 = 0i64;
                            l78 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l68)?;
                            ops::i32_store(vm, 0, l81, 4u32, l69)?;
                            ops::i32_store(vm, 0, l81, 8u32, l70)?;
                            ops::i32_store(vm, 0, l81, 12u32, l76)?;
                            ops::i32_store(vm, 0, l81, 16u32, l80)?;
                            s_i32_0 = l81;
                        } else {
                            l82 = 3i32;
                            l83 = 0i32;
                            l84 = 0i32;
                            l85 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store(vm, 0, l86, 0u32, l85)?;
                            l87 = l86;
                            l88 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l89 = s_i32_0;
                            ops::i32_store(vm, 0, l89, 0u32, l82)?;
                            ops::i32_store(vm, 0, l89, 4u32, l83)?;
                            ops::i32_store(vm, 0, l89, 8u32, l84)?;
                            ops::i32_store(vm, 0, l89, 12u32, l87)?;
                            ops::i32_store(vm, 0, l89, 16u32, l88)?;
                            s_i32_0 = l89;
                        }
                    }
                }
            }
        }
    }
    l90 = s_i32_0;
    return Ok(l90);
    }

    #[inline(never)]
    pub fn f_a0d6b01f4f06_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 1114111i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    let __t0 = l2;
    let __t1 = l6;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_a0d6b01f4f06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a0d6b01f4f06_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c46a87745081(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            l7 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_e82c6d172df2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    l4 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            l7 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_510621578cea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    l4 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            l7 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l9)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_0d8563d47944(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    l4 = 3i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 16u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            l7 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l9)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_56a81e017210(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            l11 = 0i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            l15 = 5i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l10)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_cc5f1d53d3dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1114111i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 10i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 1i32;
            l11 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l10)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store8(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_ac4c27735bed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1114111i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 8i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 1i32;
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            l15 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l16, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l18 = 0i32;
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 8u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l18)?;
                    ops::i32_store(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store8(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l26, host)?;
            l27 = s_i32_0;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l10)?;
            ops::i32_store(vm, 0, l29, 4u32, l27)?;
            ops::i32_store8(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = l29;
        }
    }
    l30 = s_i32_0;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_5d16fa869676_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 2228224i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l6, host)?;
    l7 = s_i32_0;
    l8 = 0i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
        } else {
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    let __t0 = l12;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_5d16fa869676(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5d16fa869676_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_27b0516750d4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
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
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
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
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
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
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            l6 = 0i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l13 = l12;
            l14 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l15 = l0;
            l16 = l12;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l18 = 0i32;
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l18)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    l24 = l23;
                    return Ok(l24);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l25 = s_i32_0;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
                    l27 = s_i32_0;
                    l28 = l27;
                    l29 = 48i64;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l28, l32, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l33 = l27;
                            l34 = 57i64;
                            l35 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i64_store(vm, 0, l36, 0u32, l34)?;
                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                            l37 = l36;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l33, l37, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l38 = 0i32;
                            l39 = 0i64;
                            l40 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i64_store(vm, 0, l41, 0u32, l39)?;
                            ops::i64_store(vm, 0, l41, 8u32, l40)?;
                            l42 = l41;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, l38)?;
                            ops::i32_store(vm, 0, l43, 4u32, l42)?;
                            l44 = l43;
                            return Ok(l44);
                        } else {
                        }
                    }
                }
            }
            l45 = l12;
            l46 = 1i64;
            l47 = l45;
            l48 = l46;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l47, l48, host)?;
            l49 = s_i64_0;
            l50 = l49;
            l51 = l45;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l50, l51, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l52 = 1i32;
                    l53 = l49;
                    l54 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store8(vm, 0, l55, 0u32, l52)?;
                    ops::i64_store(vm, 0, l55, 8u32, l53)?;
                    ops::i32_store8(vm, 0, l55, 16u32, l54)?;
                    s_i32_0 = l55;
                } else {
                    l56 = 0i32;
                    l57 = 0i64;
                    l58 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l56)?;
                    ops::i64_store(vm, 0, l59, 8u32, l57)?;
                    ops::i32_store8(vm, 0, l59, 16u32, l58)?;
                    s_i32_0 = l59;
                }
            }
            l60 = s_i32_0;
            l61 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                } else {
                    s_i64_0 = l61;
                }
            }
            l12 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l63 = 0i64;
    l64 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    l62 = l65;
    l66 = l1;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            l67 = l66;
            l68 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l67, l68, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_9;
            }
            l69 = l0;
            l70 = l66;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l69, l70, host)?;
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l72 = 0i32;
                    l73 = 0i64;
                    l74 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l72)?;
                    ops::i32_store(vm, 0, l77, 4u32, l76)?;
                    l78 = l77;
                    return Ok(l78);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                    l79 = s_i32_0;
                    l80 = l79;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l80, host)?;
                    l81 = s_i32_0;
                    l82 = 48i64;
                    l83 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i64_store(vm, 0, l84, 0u32, l82)?;
                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l81, l85, host)?;
                    l86 = s_i32_0;
                    l87 = 0i64;
                    l88 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                    l90 = l89;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                        } else {
                            s_i32_0 = l90;
                        }
                    }
                    l91 = s_i32_0;
                    l92 = l62;
                    l93 = 10i64;
                    l94 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l95 = s_i32_0;
                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                    l96 = l95;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l92, l96, host)?;
                    l97 = s_i32_0;
                    l98 = l97;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 8u32)?;
                            l99 = s_i32_0;
                            l100 = 1i32;
                            l101 = 0i64;
                            l102 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            l104 = l103;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, l100)?;
                            ops::i32_store(vm, 0, l105, 4u32, l104)?;
                            l106 = l105;
                            return Ok(l106);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                            l107 = s_i32_0;
                            l108 = l107;
                            l109 = l91;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l108, l109, host)?;
                            l110 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l110, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l110, 8u32)?;
                                    l111 = s_i32_0;
                                    l112 = 1i32;
                                    l113 = 0i64;
                                    l114 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i64_store(vm, 0, l115, 0u32, l113)?;
                                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, l112)?;
                                    ops::i32_store(vm, 0, l117, 4u32, l116)?;
                                    l118 = l117;
                                    return Ok(l118);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
                                    l119 = s_i32_0;
                                    l62 = l119;
                                }
                            }
                        }
                    }
                }
            }
            l120 = l66;
            l121 = 1i64;
            l122 = l120;
            l123 = l121;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l122, l123, host)?;
            l124 = s_i64_0;
            l125 = l124;
            l126 = l120;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l125, l126, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l127 = 1i32;
                    l128 = l124;
                    l129 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l130 = s_i32_0;
                    ops::i32_store8(vm, 0, l130, 0u32, l127)?;
                    ops::i64_store(vm, 0, l130, 8u32, l128)?;
                    ops::i32_store8(vm, 0, l130, 16u32, l129)?;
                    s_i32_0 = l130;
                } else {
                    l131 = 0i32;
                    l132 = 0i64;
                    l133 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l134 = s_i32_0;
                    ops::i32_store8(vm, 0, l134, 0u32, l131)?;
                    ops::i64_store(vm, 0, l134, 8u32, l132)?;
                    ops::i32_store8(vm, 0, l134, 16u32, l133)?;
                    s_i32_0 = l134;
                }
            }
            l135 = s_i32_0;
            l136 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l135, 8u32)?;
                } else {
                    s_i64_0 = l136;
                }
            }
            l66 = s_i64_0;
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l137 = 2i32;
    l138 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, l137)?;
    ops::i32_store(vm, 0, l139, 4u32, l138)?;
    l140 = l139;
    return Ok(l140);
    }

    #[inline(never)]
    pub fn f_ca6b739815a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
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
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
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
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l10 = l9;
            l11 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l12 = l0;
            l13 = l9;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l15 = 0i32;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l15)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                    l19 = s_i32_0;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                    l21 = s_i32_0;
                    l22 = l21;
                    l23 = 48i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l22, l26, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l27 = l21;
                            l28 = 57i64;
                            l29 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l27, l31, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l32 = s_i32_0;
                    l33 = l21;
                    l34 = 97i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l33, l37, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l38 = l21;
                            l39 = 102i64;
                            l40 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i64_store(vm, 0, l41, 0u32, l39)?;
                            ops::i64_store(vm, 0, l41, 8u32, l40)?;
                            l42 = l41;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l38, l42, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l43 = s_i32_0;
                    'blk_7: {
                        if l32 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l43;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l44 = 0i32;
                            l45 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, l44)?;
                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                            l47 = l46;
                            return Ok(l47);
                        } else {
                        }
                    }
                }
            }
            l48 = l9;
            l49 = 1i64;
            l50 = l48;
            l51 = l49;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l50, l51, host)?;
            l52 = s_i64_0;
            l53 = l52;
            l54 = l48;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l53, l54, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l55 = 1i32;
                    l56 = l52;
                    l57 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                    ops::i64_store(vm, 0, l58, 8u32, l56)?;
                    ops::i32_store8(vm, 0, l58, 16u32, l57)?;
                    s_i32_0 = l58;
                } else {
                    l59 = 0i32;
                    l60 = 0i64;
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                    ops::i64_store(vm, 0, l62, 8u32, l60)?;
                    ops::i32_store8(vm, 0, l62, 16u32, l61)?;
                    s_i32_0 = l62;
                }
            }
            l63 = s_i32_0;
            l64 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                } else {
                    s_i64_0 = l64;
                }
            }
            l9 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l65 = 0i32;
    l66 = l1;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            l67 = l66;
            l68 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l67, l68, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_11;
            }
            l69 = l0;
            l70 = l66;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l69, l70, host)?;
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l72 = 0i32;
                    l73 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, l72)?;
                    ops::i32_store(vm, 0, l74, 4u32, l73)?;
                    l75 = l74;
                    return Ok(l75);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                    l76 = s_i32_0;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l77, host)?;
                    l78 = s_i32_0;
                    l79 = l78;
                    l80 = 57i64;
                    l81 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l79, l83, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l84 = l78;
                            l85 = 48i64;
                            l86 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l87 = s_i32_0;
                            ops::i64_store(vm, 0, l87, 0u32, l85)?;
                            ops::i64_store(vm, 0, l87, 8u32, l86)?;
                            l88 = l87;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l84, l88, host)?;
                            l89 = s_i32_0;
                            l90 = 0i64;
                            l91 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l92 = s_i32_0;
                            ops::i64_store(vm, 0, l92, 0u32, l90)?;
                            ops::i64_store(vm, 0, l92, 8u32, l91)?;
                            l93 = l92;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
                                } else {
                                    s_i32_0 = l93;
                                }
                            }
                            l94 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l94, host)?;
                            l95 = s_i32_0;
                            l96 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                                } else {
                                    s_i32_0 = l96;
                                }
                            }
                        } else {
                            l97 = l78;
                            l98 = 87i64;
                            l99 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l97, l101, host)?;
                            l102 = s_i32_0;
                            l103 = 0i64;
                            l104 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l105 = s_i32_0;
                            ops::i64_store(vm, 0, l105, 0u32, l103)?;
                            ops::i64_store(vm, 0, l105, 8u32, l104)?;
                            l106 = l105;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 0u32)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l102, 4u32)?;
                                } else {
                                    s_i32_0 = l106;
                                }
                            }
                            l107 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l107, host)?;
                            l108 = s_i32_0;
                            l109 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
                                } else {
                                    s_i32_0 = l109;
                                }
                            }
                        }
                    }
                    l110 = s_i32_0;
                    l111 = l65;
                    l112 = 16i32;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l111, host)?;
                    l113 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l112, host)?;
                    l114 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l113, l114, host)?;
                    l115 = s_i64_0;
                    l116 = l115;
                    l117 = 4294967295i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l116, l117, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l118 = 1i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, l115, host)?;
                            l119 = s_i32_0;
                            l120 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store8(vm, 0, l121, 0u32, l118)?;
                            ops::i32_store(vm, 0, l121, 4u32, l119)?;
                            ops::i32_store8(vm, 0, l121, 8u32, l120)?;
                            s_i32_0 = l121;
                        } else {
                            l122 = 0i32;
                            l123 = 0i32;
                            l124 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l122)?;
                            ops::i32_store(vm, 0, l125, 4u32, l123)?;
                            ops::i32_store8(vm, 0, l125, 8u32, l124)?;
                            s_i32_0 = l125;
                        }
                    }
                    l126 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 8u32)?;
                            l127 = s_i32_0;
                            l128 = 1i32;
                            l129 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l130 = s_i32_0;
                            ops::i32_store(vm, 0, l130, 0u32, l128)?;
                            ops::i32_store(vm, 0, l130, 4u32, l129)?;
                            l131 = l130;
                            return Ok(l131);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                            l132 = s_i32_0;
                            l133 = l132;
                            l134 = l110;
                            l135 = l133;
                            l136 = l134;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l135, l136, host)?;
                            l137 = s_i32_0;
                            l138 = l137;
                            l139 = l133;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l138, l139, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l140 = 1i32;
                                    l141 = l137;
                                    l142 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l143 = s_i32_0;
                                    ops::i32_store8(vm, 0, l143, 0u32, l140)?;
                                    ops::i32_store(vm, 0, l143, 4u32, l141)?;
                                    ops::i32_store8(vm, 0, l143, 8u32, l142)?;
                                    s_i32_0 = l143;
                                } else {
                                    l144 = 0i32;
                                    l145 = 0i32;
                                    l146 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l147 = s_i32_0;
                                    ops::i32_store8(vm, 0, l147, 0u32, l144)?;
                                    ops::i32_store(vm, 0, l147, 4u32, l145)?;
                                    ops::i32_store8(vm, 0, l147, 8u32, l146)?;
                                    s_i32_0 = l147;
                                }
                            }
                            l148 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l148, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l148, 8u32)?;
                                    l149 = s_i32_0;
                                    l150 = 1i32;
                                    l151 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l152 = s_i32_0;
                                    ops::i32_store(vm, 0, l152, 0u32, l150)?;
                                    ops::i32_store(vm, 0, l152, 4u32, l151)?;
                                    l153 = l152;
                                    return Ok(l153);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l148, 4u32)?;
                                    l154 = s_i32_0;
                                    l65 = l154;
                                }
                            }
                        }
                    }
                }
            }
            l155 = l66;
            l156 = 1i64;
            l157 = l155;
            l158 = l156;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l157, l158, host)?;
            l159 = s_i64_0;
            l160 = l159;
            l161 = l155;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l160, l161, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    l162 = 1i32;
                    l163 = l159;
                    l164 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l165 = s_i32_0;
                    ops::i32_store8(vm, 0, l165, 0u32, l162)?;
                    ops::i64_store(vm, 0, l165, 8u32, l163)?;
                    ops::i32_store8(vm, 0, l165, 16u32, l164)?;
                    s_i32_0 = l165;
                } else {
                    l166 = 0i32;
                    l167 = 0i64;
                    l168 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store8(vm, 0, l169, 0u32, l166)?;
                    ops::i64_store(vm, 0, l169, 8u32, l167)?;
                    ops::i32_store8(vm, 0, l169, 16u32, l168)?;
                    s_i32_0 = l169;
                }
            }
            vm.deduct_1(host)?;
            l170 = s_i32_0;
            l171 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l170, 8u32)?;
                } else {
                    s_i64_0 = l171;
                }
            }
            l66 = s_i64_0;
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l172 = 2i32;
    l173 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l174 = s_i32_0;
    ops::i32_store(vm, 0, l174, 0u32, l172)?;
    ops::i32_store(vm, 0, l174, 4u32, l173)?;
    l175 = l174;
    return Ok(l175);
    }

    #[inline(never)]
    pub fn f_291dc3288e9d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l3;
            l7 = 1i64;
            l8 = l6;
            l9 = l7;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l10 = 1i32;
                    l11 = l6;
                    l12 = l7;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, l12, host)?;
                    l13 = s_i64_0;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l10)?;
                    ops::i64_store(vm, 0, l15, 8u32, l13)?;
                    ops::i32_store8(vm, 0, l15, 16u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    l17 = 0i64;
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                    ops::i64_store(vm, 0, l19, 8u32, l17)?;
                    ops::i32_store8(vm, 0, l19, 16u32, l18)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            l21 = 0i64;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                } else {
                    s_i64_0 = l21;
                }
            }
            l3 = s_i64_0;
            l22 = l2;
            l23 = l0;
            l24 = l3;
            l25 = l24;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l23, host)?;
            l26 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    l28 = l23;
                    l29 = l24;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l28, l29, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l27)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = l31;
                } else {
                    l32 = 0i32;
                    l33 = 0i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l32)?;
                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                    s_i32_0 = l37;
                }
            }
            l38 = s_i32_0;
            l39 = 48i64;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                } else {
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l22, l44, host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l45 = s_i32_0;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_ed6d85324bea_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = 48i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 16u32, l10)?;
            l12 = l11;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 40i64, host)?;
    l13 = s_i32_0;
    l14 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l15 = l14;
            l16 = 0i64;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l19, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l20 = l14;
            l21 = 10i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l24, host)?;
            l25 = s_i32_0;
            l26 = 0i64;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                } else {
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            l31 = l13;
            l32 = 48i64;
            l33 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            l36 = l30;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
            l37 = s_i32_0;
            l38 = 48i64;
            l39 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                } else {
                    s_i32_0 = l41;
                }
            }
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l42, host)?;
            l43 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l31, l43, host)?;
            l44 = l14;
            l45 = 10i64;
            l46 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i64_store(vm, 0, l47, 0u32, l45)?;
            ops::i64_store(vm, 0, l47, 8u32, l46)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l44, l48, host)?;
            l49 = s_i32_0;
            l50 = 0i64;
            l51 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                } else {
                    s_i32_0 = l53;
                }
            }
            l14 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l13, host)?;
    l54 = s_i32_0;
    let __t0 = l54;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
    }

    #[inline(never)]
    pub fn f_ed6d85324bea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ed6d85324bea_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9d3f2cae5cb5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 48i64;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l7)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l10 = s_i32_0;
    l11 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l12 = l11;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l14 = l11;
            l15 = 15i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l15, host)?;
            l16 = s_i32_0;
            l17 = l16;
            l18 = 10i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l19 = 48i32;
                    l20 = l16;
                    l21 = l19;
                    l22 = l20;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l21, l22, host)?;
                    l23 = s_i32_0;
                    l24 = l23;
                    l25 = l19;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l24, l25, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l26 = 1i32;
                            l27 = l23;
                            l28 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                            ops::i32_store(vm, 0, l29, 4u32, l27)?;
                            ops::i32_store8(vm, 0, l29, 8u32, l28)?;
                            s_i32_0 = l29;
                        } else {
                            l30 = 0i32;
                            l31 = 0i32;
                            l32 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                            ops::i32_store(vm, 0, l33, 4u32, l31)?;
                            ops::i32_store8(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = l33;
                        }
                    }
                    l34 = s_i32_0;
                    l35 = 48i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                        } else {
                            s_i32_0 = l35;
                        }
                    }
                } else {
                    l36 = 87i32;
                    l37 = l16;
                    l38 = l36;
                    l39 = l37;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l38, l39, host)?;
                    l40 = s_i32_0;
                    l41 = l40;
                    l42 = l36;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l41, l42, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l43 = 1i32;
                            l44 = l40;
                            l45 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l43)?;
                            ops::i32_store(vm, 0, l46, 4u32, l44)?;
                            ops::i32_store8(vm, 0, l46, 8u32, l45)?;
                            s_i32_0 = l46;
                        } else {
                            l47 = 0i32;
                            l48 = 0i32;
                            l49 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store(vm, 0, l50, 4u32, l48)?;
                            ops::i32_store8(vm, 0, l50, 8u32, l49)?;
                            s_i32_0 = l50;
                        }
                    }
                    l51 = s_i32_0;
                    l52 = 97i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                        } else {
                            s_i32_0 = l52;
                        }
                    }
                }
            }
            l53 = s_i32_0;
            l54 = l10;
            l55 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l55, host)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l56, host)?;
            l57 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l54, l57, host)?;
            l58 = l11;
            l59 = 16i32;
            l60 = l59;
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, l61, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l62 = 0i32;
                    l63 = 0i32;
                    l64 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l62)?;
                    ops::i32_store(vm, 0, l65, 4u32, l63)?;
                    ops::i32_store8(vm, 0, l65, 8u32, l64)?;
                    s_i32_0 = l65;
                } else {
                    l66 = 1i32;
                    l67 = l58;
                    l68 = l59;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l67, l68, host)?;
                    l69 = s_i32_0;
                    l70 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l66)?;
                    ops::i32_store(vm, 0, l71, 4u32, l69)?;
                    ops::i32_store8(vm, 0, l71, 8u32, l70)?;
                    s_i32_0 = l71;
                }
            }
            l72 = s_i32_0;
            l73 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                } else {
                    s_i32_0 = l73;
                }
            }
            l11 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l10, host)?;
    l74 = s_i32_0;
    let __t0 = l74;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 14usize, __t0);
    }

    #[inline(never)]
    pub fn f_9d3f2cae5cb5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9d3f2cae5cb5_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_72b0c1874e82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l3 = s_i32_0;
    l4 = l3;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l6)?;
            l8 = l7;
            l9 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l5)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l11 = s_i32_0;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 102i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l17, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l18 = 0i32;
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, l19)?;
                    l21 = l20;
                    l22 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l18)?;
                    ops::i32_store(vm, 0, l23, 4u32, l21)?;
                    ops::i32_store8(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = l23;
                } else {
                    l24 = l0;
                    l25 = 1i64;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l24, l25, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                    l27 = s_i32_0;
                    l28 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l27, l28, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l29 = 0i32;
                            l30 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, l30)?;
                            l32 = l31;
                            l33 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                            ops::i32_store(vm, 0, l34, 4u32, l32)?;
                            ops::i32_store8(vm, 0, l34, 8u32, l33)?;
                            s_i32_0 = l34;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                            l35 = s_i32_0;
                            l36 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    l37 = 0i32;
                                    l38 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, l38)?;
                                    l40 = l39;
                                    l41 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store8(vm, 0, l42, 0u32, l37)?;
                                    ops::i32_store(vm, 0, l42, 4u32, l40)?;
                                    ops::i32_store8(vm, 0, l42, 8u32, l41)?;
                                    s_i32_0 = l42;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                    l43 = s_i32_0;
                                    l44 = l43;
                                    l45 = 1114111i64;
                                    l46 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l47 = s_i32_0;
                                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                    l48 = l47;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l44, l48, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l49 = 0i32;
                                            l50 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l51 = s_i32_0;
                                            ops::i32_store(vm, 0, l51, 0u32, l50)?;
                                            l52 = l51;
                                            l53 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l54 = s_i32_0;
                                            ops::i32_store8(vm, 0, l54, 0u32, l49)?;
                                            ops::i32_store(vm, 0, l54, 4u32, l52)?;
                                            ops::i32_store8(vm, 0, l54, 8u32, l53)?;
                                            s_i32_0 = l54;
                                        } else {
                                            l55 = 1i32;
                                            l56 = l43;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l56, host)?;
                                            l57 = s_i32_0;
                                            l58 = 0i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                                } else {
                                                    s_i32_0 = l58;
                                                }
                                            }
                                            l59 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l60 = s_i32_0;
                                            ops::i32_store(vm, 0, l60, 0u32, l59)?;
                                            l61 = l60;
                                            l62 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l63 = s_i32_0;
                                            ops::i32_store8(vm, 0, l63, 0u32, l55)?;
                                            ops::i32_store(vm, 0, l63, 4u32, l61)?;
                                            ops::i32_store8(vm, 0, l63, 8u32, l62)?;
                                            s_i32_0 = l63;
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
    l64 = s_i32_0;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_9827a0b6c5bf_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            l7 = l6;
            l8 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l10 = s_i32_0;
            l11 = l10;
            let __t0 = l11;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        }
    }
    l12 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
    }

    #[inline(never)]
    pub fn f_9827a0b6c5bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9827a0b6c5bf_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e6d343ba6883_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    l1 = 102i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
    l9 = s_i32_0;
    l10 = l6;
    l11 = l9;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
    l12 = s_i32_0;
    let __t0 = l12;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
    }

    #[inline(never)]
    pub fn f_e6d343ba6883(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e6d343ba6883_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b4ca9bb8026e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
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
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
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
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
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
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l11 = s_i32_0;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            l14 = l13;
            l15 = 102i64;
            l16 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l18, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l19 = l0;
                    l20 = 1i64;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l19, l20, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    l22 = s_i32_0;
                    l23 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l22, l23, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l24 = 0i32;
                            l25 = 0i64;
                            l26 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l27 = s_i32_0;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            l29 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store8(vm, 0, l30, 0u32, l24)?;
                            ops::i32_store(vm, 0, l30, 4u32, l28)?;
                            ops::i32_store8(vm, 0, l30, 8u32, l29)?;
                            s_i32_0 = l30;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                            l31 = s_i32_0;
                            l32 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l31, l32, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    l33 = 0i32;
                                    l34 = 0i64;
                                    l35 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l36 = s_i32_0;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    l37 = l36;
                                    l38 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store8(vm, 0, l39, 0u32, l33)?;
                                    ops::i32_store(vm, 0, l39, 4u32, l37)?;
                                    ops::i32_store8(vm, 0, l39, 8u32, l38)?;
                                    s_i32_0 = l39;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                                    l40 = s_i32_0;
                                    l41 = l40;
                                    l42 = 1114111i64;
                                    l43 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                    l45 = l44;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l45, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l46 = 0i32;
                                            l47 = 0i64;
                                            l48 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l49 = s_i32_0;
                                            ops::i64_store(vm, 0, l49, 0u32, l47)?;
                                            ops::i64_store(vm, 0, l49, 8u32, l48)?;
                                            l50 = l49;
                                            l51 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l52 = s_i32_0;
                                            ops::i32_store8(vm, 0, l52, 0u32, l46)?;
                                            ops::i32_store(vm, 0, l52, 4u32, l50)?;
                                            ops::i32_store8(vm, 0, l52, 8u32, l51)?;
                                            s_i32_0 = l52;
                                        } else {
                                            l53 = 1i32;
                                            l54 = 2228224i64;
                                            l55 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l56 = s_i32_0;
                                            ops::i64_store(vm, 0, l56, 0u32, l54)?;
                                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                                            l57 = l56;
                                            l58 = l40;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                                            l59 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    l60 = 0i32;
                                                    l61 = 0i64;
                                                    l62 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l63 = s_i32_0;
                                                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                                    l64 = l63;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 8u32)?;
                                                    l65 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l66 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l66, 0u32, l60)?;
                                                    ops::i32_store(vm, 0, l66, 4u32, l64)?;
                                                    ops::i32_store8(vm, 0, l66, 8u32, l65)?;
                                                    l67 = l66;
                                                    return Ok(l67);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                            l68 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l68, host)?;
                                            l69 = s_i32_0;
                                            l70 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l71 = s_i32_0;
                                            ops::i32_store8(vm, 0, l71, 0u32, l53)?;
                                            ops::i32_store(vm, 0, l71, 4u32, l69)?;
                                            ops::i32_store8(vm, 0, l71, 8u32, l70)?;
                                            s_i32_0 = l71;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    l72 = l13;
                    l73 = 117i64;
                    l74 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l72, l76, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l77 = l0;
                            l78 = 1i64;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l77, l78, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                            l80 = s_i32_0;
                            l81 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l80, l81, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l82 = 0i32;
                                    l83 = 0i64;
                                    l84 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                                    l86 = l85;
                                    l87 = 6i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store8(vm, 0, l88, 0u32, l82)?;
                                    ops::i32_store(vm, 0, l88, 4u32, l86)?;
                                    ops::i32_store8(vm, 0, l88, 8u32, l87)?;
                                    s_i32_0 = l88;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                                    l89 = s_i32_0;
                                    l90 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l89, l90, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            l91 = 0i32;
                                            l92 = 0i64;
                                            l93 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l94 = s_i32_0;
                                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                            l95 = l94;
                                            l96 = 10i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l97 = s_i32_0;
                                            ops::i32_store8(vm, 0, l97, 0u32, l91)?;
                                            ops::i32_store(vm, 0, l97, 4u32, l95)?;
                                            ops::i32_store8(vm, 0, l97, 8u32, l96)?;
                                            s_i32_0 = l97;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                                            l98 = s_i32_0;
                                            l99 = l98;
                                            l100 = 1114111i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l99, l100, host)?;
                                            'blk_10: {
                                                if s_i32_0 != 0 {
                                                    l101 = 0i32;
                                                    l102 = 0i64;
                                                    l103 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l104 = s_i32_0;
                                                    ops::i64_store(vm, 0, l104, 0u32, l102)?;
                                                    ops::i64_store(vm, 0, l104, 8u32, l103)?;
                                                    l105 = l104;
                                                    l106 = 10i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l107 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l107, 0u32, l101)?;
                                                    ops::i32_store(vm, 0, l107, 4u32, l105)?;
                                                    ops::i32_store8(vm, 0, l107, 8u32, l106)?;
                                                    s_i32_0 = l107;
                                                } else {
                                                    l108 = 1i32;
                                                    l109 = l98;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l109, host)?;
                                                    l110 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l110, host)?;
                                                    l111 = s_i32_0;
                                                    l112 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l113 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l113, 0u32, l108)?;
                                                    ops::i32_store(vm, 0, l113, 4u32, l111)?;
                                                    ops::i32_store8(vm, 0, l113, 8u32, l112)?;
                                                    s_i32_0 = l113;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            l114 = l13;
                            l115 = 108i64;
                            l116 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l117 = s_i32_0;
                            ops::i64_store(vm, 0, l117, 0u32, l115)?;
                            ops::i64_store(vm, 0, l117, 8u32, l116)?;
                            l118 = l117;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l114, l118, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l119 = l0;
                                    l120 = 1i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l119, l120, host)?;
                                    l121 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                    l122 = s_i32_0;
                                    l123 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l122, l123, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l124 = 0i32;
                                            l125 = 0i64;
                                            l126 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l127 = s_i32_0;
                                            ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                            ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                            l128 = l127;
                                            l129 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l130 = s_i32_0;
                                            ops::i32_store8(vm, 0, l130, 0u32, l124)?;
                                            ops::i32_store(vm, 0, l130, 4u32, l128)?;
                                            ops::i32_store8(vm, 0, l130, 8u32, l129)?;
                                            s_i32_0 = l130;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                            l131 = s_i32_0;
                                            l132 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l131, l132, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l133 = 0i32;
                                                    l134 = 0i64;
                                                    l135 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l136 = s_i32_0;
                                                    ops::i64_store(vm, 0, l136, 0u32, l134)?;
                                                    ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                                    l137 = l136;
                                                    l138 = 5i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l139 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l139, 0u32, l133)?;
                                                    ops::i32_store(vm, 0, l139, 4u32, l137)?;
                                                    ops::i32_store8(vm, 0, l139, 8u32, l138)?;
                                                    s_i32_0 = l139;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                                                    l140 = s_i32_0;
                                                    l141 = 1i32;
                                                    l142 = l140;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l142, host)?;
                                                    l143 = s_i32_0;
                                                    l144 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l145 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l145, 0u32, l141)?;
                                                    ops::i32_store(vm, 0, l145, 4u32, l143)?;
                                                    ops::i32_store8(vm, 0, l145, 8u32, l144)?;
                                                    s_i32_0 = l145;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    l146 = l0;
                                    l147 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l146, l147, host)?;
                                    l148 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l148, 0u32)?;
                                    l149 = s_i32_0;
                                    l150 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l149, l150, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            l151 = 0i32;
                                            l152 = 0i64;
                                            l153 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l154 = s_i32_0;
                                            ops::i64_store(vm, 0, l154, 0u32, l152)?;
                                            ops::i64_store(vm, 0, l154, 8u32, l153)?;
                                            l155 = l154;
                                            l156 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l157 = s_i32_0;
                                            ops::i32_store8(vm, 0, l157, 0u32, l151)?;
                                            ops::i32_store(vm, 0, l157, 4u32, l155)?;
                                            ops::i32_store8(vm, 0, l157, 8u32, l156)?;
                                            s_i32_0 = l157;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l148, 0u32)?;
                                            l158 = s_i32_0;
                                            l159 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l158, l159, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    l160 = 0i32;
                                                    l161 = 0i64;
                                                    l162 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l163 = s_i32_0;
                                                    ops::i64_store(vm, 0, l163, 0u32, l161)?;
                                                    ops::i64_store(vm, 0, l163, 8u32, l162)?;
                                                    l164 = l163;
                                                    l165 = 8i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l166 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l166, 0u32, l160)?;
                                                    ops::i32_store(vm, 0, l166, 4u32, l164)?;
                                                    ops::i32_store8(vm, 0, l166, 8u32, l165)?;
                                                    s_i32_0 = l166;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l148, 4u32)?;
                                                    l167 = s_i32_0;
                                                    l168 = l167;
                                                    l169 = 1114111i64;
                                                    l170 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l171 = s_i32_0;
                                                    ops::i64_store(vm, 0, l171, 0u32, l169)?;
                                                    ops::i64_store(vm, 0, l171, 8u32, l170)?;
                                                    l172 = l171;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l168, l172, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l173 = 0i32;
                                                            l174 = 0i64;
                                                            l175 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l176 = s_i32_0;
                                                            ops::i64_store(vm, 0, l176, 0u32, l174)?;
                                                            ops::i64_store(vm, 0, l176, 8u32, l175)?;
                                                            l177 = l176;
                                                            l178 = 8i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l179 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l179, 0u32, l173)?;
                                                            ops::i32_store(vm, 0, l179, 4u32, l177)?;
                                                            ops::i32_store8(vm, 0, l179, 8u32, l178)?;
                                                            s_i32_0 = l179;
                                                        } else {
                                                            l180 = 1i32;
                                                            l181 = 1114112i64;
                                                            l182 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l183 = s_i32_0;
                                                            ops::i64_store(vm, 0, l183, 0u32, l181)?;
                                                            ops::i64_store(vm, 0, l183, 8u32, l182)?;
                                                            l184 = l183;
                                                            l185 = l167;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l184, l185, host)?;
                                                            l186 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l186, 0u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    l187 = 0i32;
                                                                    l188 = 0i64;
                                                                    l189 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l190 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l190, 0u32, l188)?;
                                                                    ops::i64_store(vm, 0, l190, 8u32, l189)?;
                                                                    l191 = l190;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l186, 8u32)?;
                                                                    l192 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                    l193 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l193, 0u32, l187)?;
                                                                    ops::i32_store(vm, 0, l193, 4u32, l191)?;
                                                                    ops::i32_store8(vm, 0, l193, 8u32, l192)?;
                                                                    l194 = l193;
                                                                    return Ok(l194);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l186, 4u32)?;
                                                            l195 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l195, host)?;
                                                            l196 = s_i32_0;
                                                            l197 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l198 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l198, 0u32, l180)?;
                                                            ops::i32_store(vm, 0, l198, 4u32, l196)?;
                                                            ops::i32_store8(vm, 0, l198, 8u32, l197)?;
                                                            s_i32_0 = l198;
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
    l199 = s_i32_0;
    return Ok(l199);
    }

    #[inline(never)]
    pub fn f_25f8f6eaa5d1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            l4 = 0i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l11 = s_i32_0;
            l12 = l11;
            let __t0 = l12;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        }
    }
    l13 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
    }

    #[inline(never)]
    pub fn f_25f8f6eaa5d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_25f8f6eaa5d1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c429004dce19_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l5 = s_i32_0;
            l6 = 117i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            l12 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l13, host)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            l14 = s_i32_0;
            l15 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l15, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l16 = s_i32_0;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l18, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    l19 = s_i32_0;
                    l20 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l19, l20, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
                            l21 = s_i32_0;
                            l22 = 102i64;
                            l23 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            l25 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                            ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l26, 16u32, l25)?;
                            l27 = l26;
                            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l28, host)?;
                            l29 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l29, host)?;
                            l30 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l27, l30, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 16u32)?;
                            l31 = s_i32_0;
                            l32 = 108i64;
                            l33 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i64_store(vm, 0, l34, 0u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                            ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l36, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l36, 16u32, l35)?;
                            l37 = l36;
                            l38 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l38, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l37, l39, host)?;
                        }
                    }
                }
            }
        }
    }
    l40 = s_i32_0;
    l41 = l40;
    let __t0 = l41;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t0);
    }

    #[inline(never)]
    pub fn f_c429004dce19(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c429004dce19_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ff549a208b37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 16u32, l1)?;
    l3 = l2;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_3e5bff68d031(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_155d3f0a98ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l4 = s_i32_0;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 4i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_f23dab7ea901(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = l0;
    l3 = l2;
    l4 = 65i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l2;
            l6 = 90i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = l2;
            l8 = 32i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            l2 = s_i32_0;
        } else {
        }
    }
    l9 = l1;
    l10 = l9;
    l11 = 65i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = l9;
            l13 = 90i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, l13, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l14 = l9;
            l15 = 32i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, l15, host)?;
            l9 = s_i32_0;
        } else {
        }
    }
    l16 = l2;
    l17 = l9;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l17, host)?;
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_1f99962fced9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l6 = s_i32_0;
            l7 = l6;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l8 = s_i32_0;
            l9 = l8;
            let __t1 = l9;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_1f99962fced9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1f99962fced9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1305d760a617(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    l2 = 0i32;
    l3 = 0i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l1)?;
    ops::i32_store8(vm, 0, l7, 4u32, l2)?;
    ops::i32_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_3981f37ee472(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l3, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l3;
            l9 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            l13 = 0i64;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l12)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            s_i32_0 = l17;
        }
    }
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l19 = s_i32_0;
            s_i32_0 = l19;
        } else {
            s_i32_0 = l2;
        }
    }
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_c107dfac37a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l3, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l3;
            l9 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 1u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i32_store8(vm, 0, l14, 1u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 1u32)?;
            l16 = s_i32_0;
            s_i32_0 = l16;
        } else {
            s_i32_0 = l2;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_ddf2a5359b8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 1i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                        l9 = s_i32_0;
                        l10 = l1;
                        l11 = l9;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, l11, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l8, 8u32)?;
                        l12 = s_i32_0;
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_44d5d22c68f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l2, host)?;
    l4 = s_i64_0;
    l5 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, l5, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l6 = l3;
    l7 = 1114664i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, l10, host)?;
    l11 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_3: {
                l16 = l15;
                l17 = 1114367i64;
                l18 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l19 = s_i32_0;
                ops::i64_store(vm, 0, l19, 0u32, l17)?;
                ops::i64_store(vm, 0, l19, 8u32, l18)?;
                l20 = l19;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, l20, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l21 = l15;
                        l22 = 1114665i64;
                        l23 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l24 = s_i32_0;
                        ops::i64_store(vm, 0, l24, 0u32, l22)?;
                        ops::i64_store(vm, 0, l24, 8u32, l23)?;
                        l25 = l24;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l25, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l26 = l3;
                        l27 = 1114367i64;
                        l28 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l29 = s_i32_0;
                        ops::i64_store(vm, 0, l29, 0u32, l27)?;
                        ops::i64_store(vm, 0, l29, 8u32, l28)?;
                        l30 = l29;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l26, l30, host)?;
                    } else {
                    }
                }
                l31 = l3;
                l32 = l15;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l31, l32, host)?;
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l33 = l3;
    l34 = 1114665i64;
    l35 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l33, l37, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l38 = s_i32_0;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_0bc81c381122(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, l1)?;
    ops::i32_store(vm, 0, l6, 4u32, l3)?;
    ops::i32_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_cb94665654c3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = l0;
    l5 = 0i64;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, l5, l9, host)?;
    l10 = s_i32_0;
    l11 = 1114664i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l14, host)?;
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_9db9df36c032(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            l8 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l9 = l0;
            l10 = l6;
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l9, l10, l14, host)?;
            l15 = s_i32_0;
            l16 = l1;
            l17 = l6;
            l18 = 1114112i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l16, l17, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l22, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l23 = 0i32;
                    return Ok(l23);
                } else {
                }
            }
            l24 = l6;
            l25 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l24, l25, host)?;
            l6 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l26 = 1i32;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_01870c64f7e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            l8 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l9 = l0;
            l10 = l6;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l9, l10, l11, host)?;
            l12 = s_i32_0;
            l13 = l1;
            l14 = l6;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l13, l14, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l16, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l17 = 0i32;
                    return Ok(l17);
                } else {
                }
            }
            l18 = l6;
            l19 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l18, l19, host)?;
            l6 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l20 = 1i32;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_b1c29b7d44f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                l7 = l6;
                l8 = l1;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l9 = 1i32;
                        return Ok(l9);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_8f27a7869e10(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    l7 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, l7, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l5 = s_i32_0;
    l8 = l5;
    l9 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l9, host)?;
    l10 = l5;
    l11 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l11, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_d36337e7a374(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 8589934592i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 12884901887i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l10, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_bc457a90b0a2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1114358i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l6 = l0;
            l7 = 1114359i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l10, host)?;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_ceb53905f578(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1114361i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l6 = l0;
            l7 = 1114362i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l10, host)?;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_b98bd4e44984(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l16: i32 = 0i32;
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
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l4 = l3;
            l5 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l3;
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l6, l7, l11, host)?;
            l12 = s_i32_0;
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l13 = l16;
            l17 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l18 = 1114360i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l13 = l20;
                } else {
                    l21 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l21, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l22 = 1114363i64;
                            l23 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            l13 = l24;
                        } else {
                            l25 = l3;
                            return Ok(l25);
                        }
                    }
                }
            }
            l26 = l3;
            l27 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l26, l27, host)?;
            l3 = s_i64_0;
            l28 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    l29 = l3;
                    l30 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l31 = l0;
                    l32 = l3;
                    l33 = 1114112i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l31, l32, l36, host)?;
                    l37 = s_i32_0;
                    l38 = l37;
                    l39 = 1114367i64;
                    l40 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l38, l42, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l43 = l3;
                            l44 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l43, l44, host)?;
                            l3 = s_i64_0;
                            l45 = l3;
                            l46 = l2;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l45, l46, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l3 = l2;
                                } else {
                                }
                            }
                        } else {
                            l47 = l3;
                            l48 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l47, l48, host)?;
                            l3 = s_i64_0;
                            l49 = l37;
                            l50 = l13;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l49, l50, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l28 = 1i32;
                                    break 'blk_5;
                                } else {
                                }
                            }
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l28, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l51 = l3;
                    return Ok(l51);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l52 = l3;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_092da10f2023(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
    l3 = s_i64_0;
    l4 = l0;
    l5 = l3;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    l7 = l5;
    l8 = l6;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l9 = l6;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l4, host)?;
            l10 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            l12 = l4;
            l13 = l5;
            l14 = l6;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l12, l13, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l11)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            s_i32_0 = l16;
        } else {
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            s_i32_0 = l20;
        }
    }
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l22 = s_i32_0;
            s_i32_0 = l22;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_b4d2a60f1c09(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut l79: i64 = 0i64;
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
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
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
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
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
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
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
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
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
                l7 = l6;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
                l8 = s_i32_0;
                l9 = l8;
                l10 = 127i64;
                l11 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l12 = s_i32_0;
                ops::i64_store(vm, 0, l12, 0u32, l10)?;
                ops::i64_store(vm, 0, l12, 8u32, l11)?;
                l13 = l12;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l13, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l14 = 0i32;
                        return Ok(l14);
                    } else {
                    }
                }
                l15 = l8;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 1u32)?;
                        l17 = s_i32_0;
                        l18 = l1;
                        l19 = l17;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l18, l19, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 2u32)?;
                        l20 = s_i32_0;
                        l21 = 0i32;
                        return Ok(l21);
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
    l22 = s_i32_0;
    l23 = 0i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l22, host)?;
    l24 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            l25 = l23;
            l26 = l24;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l25, l26, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            l27 = l22;
            l28 = l23;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l27, l28, l29, host)?;
            l30 = s_i32_0;
            l31 = l30;
            l32 = 32i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l31, l32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l33 = l30;
                    l34 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l33, l34, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l35 = l30;
                            l36 = 10i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l35, l36, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l37 = l30;
                                    l38 = 13i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l37, l38, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l39 = l23;
                    l40 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l39, l40, host)?;
                    l23 = s_i64_0;
                } else {
                    break 'blk_6;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            l41 = l24;
            l42 = l23;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l41, l42, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_12;
            }
            l43 = l24;
            l44 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l43, l44, host)?;
            l45 = s_i64_0;
            l46 = l22;
            l47 = l45;
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l46, l47, l48, host)?;
            l49 = s_i32_0;
            l50 = l49;
            l51 = 32i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l50, l51, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l52 = l49;
                    l53 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l52, l53, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l54 = l49;
                            l55 = 10i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l54, l55, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l56 = l49;
                                    l57 = 13i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l56, l57, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l24 = l45;
                } else {
                    break 'blk_12;
                }
            }
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l58 = l22;
    l59 = l23;
    l60 = l24;
    l61 = l59;
    l62 = l60;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l61, l62, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l63 = l60;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l58, host)?;
            l64 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l63, l64, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l65 = 1i32;
            l66 = l58;
            l67 = l59;
            l68 = l60;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l66, l67, l68, host)?;
            l69 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l70 = s_i32_0;
            ops::i32_store8(vm, 0, l70, 0u32, l65)?;
            ops::i32_store(vm, 0, l70, 4u32, l69)?;
            s_i32_0 = l70;
        } else {
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l71)?;
            ops::i32_store(vm, 0, l74, 4u32, l73)?;
            s_i32_0 = l74;
        }
    }
    l75 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
            l76 = s_i32_0;
            s_i32_0 = l76;
        } else {
            l77 = 0i32;
            return Ok(l77);
        }
    }
    l78 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l78, host)?;
    l79 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l80, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l80, 16u32, 8319381534359373358i64)?;
    ops::i32_store8(vm, 0, l80, 24u32, 58i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l82, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l82, 16u32, 4211838038318411590i64)?;
    l83 = l82;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 23i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
    ops::i32_store(vm, 0, l84, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l84, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l84, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l84, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l84, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l84, 19u32, 109i32)?;
    ops::i32_store8(vm, 0, l84, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l84, 21u32, 116i32)?;
    ops::i32_store8(vm, 0, l84, 22u32, 95i32)?;
    l85 = l84;
    l86 = 0i64;
    l87 = l79;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l81, host)?;
    l88 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l87, l88, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            l89 = l78;
            l90 = 0i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l81, host)?;
            l91 = s_i64_0;
            l92 = l90;
            l93 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l92, l93, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l94 = l91;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l89, host)?;
                    l95 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l94, l95, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    l96 = 1i32;
                    l97 = l89;
                    l98 = l90;
                    l99 = l91;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l97, l98, l99, host)?;
                    l100 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store8(vm, 0, l101, 0u32, l96)?;
                    ops::i32_store(vm, 0, l101, 4u32, l100)?;
                    s_i32_0 = l101;
                } else {
                    l102 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store8(vm, 0, l105, 0u32, l102)?;
                    ops::i32_store(vm, 0, l105, 4u32, l104)?;
                    s_i32_0 = l105;
                }
            }
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
                    l107 = s_i32_0;
                    l108 = l107;
                    l109 = l81;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l108, l109, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l110 = s_i32_0;
            'blk_25: {
                if l110 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l81, host)?;
                    l86 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    l111 = l86;
    l112 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l111, l112, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l113 = l79;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l83, host)?;
            l114 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l113, l114, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l115 = l78;
            l116 = 0i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l83, host)?;
            l117 = s_i64_0;
            l118 = l116;
            l119 = l117;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l118, l119, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l120 = l117;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l115, host)?;
                    l121 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l120, l121, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_29: {
                if s_i32_0 != 0 {
                    l122 = 1i32;
                    l123 = l115;
                    l124 = l116;
                    l125 = l117;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l123, l124, l125, host)?;
                    l126 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store8(vm, 0, l127, 0u32, l122)?;
                    ops::i32_store(vm, 0, l127, 4u32, l126)?;
                    s_i32_0 = l127;
                } else {
                    l128 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                    l130 = l129;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store8(vm, 0, l131, 0u32, l128)?;
                    ops::i32_store(vm, 0, l131, 4u32, l130)?;
                    s_i32_0 = l131;
                }
            }
            l132 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
                    l133 = s_i32_0;
                    l134 = l133;
                    l135 = l83;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l134, l135, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l136 = s_i32_0;
            'blk_31: {
                if l136 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l83, host)?;
                    l86 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    l137 = l86;
    l138 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l137, l138, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l139 = l79;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l85, host)?;
            l140 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l139, l140, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_33: {
        if s_i32_0 != 0 {
            l141 = l78;
            l142 = 0i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l85, host)?;
            l143 = s_i64_0;
            l144 = l142;
            l145 = l143;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l144, l145, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l146 = l143;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l141, host)?;
                    l147 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l146, l147, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    l148 = 1i32;
                    l149 = l141;
                    l150 = l142;
                    l151 = l143;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l149, l150, l151, host)?;
                    l152 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l153 = s_i32_0;
                    ops::i32_store8(vm, 0, l153, 0u32, l148)?;
                    ops::i32_store(vm, 0, l153, 4u32, l152)?;
                    s_i32_0 = l153;
                } else {
                    l154 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    l156 = l155;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store8(vm, 0, l157, 0u32, l154)?;
                    ops::i32_store(vm, 0, l157, 4u32, l156)?;
                    s_i32_0 = l157;
                }
            }
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 0u32)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l158, 4u32)?;
                    l159 = s_i32_0;
                    l160 = l159;
                    l161 = l85;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l160, l161, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l162 = s_i32_0;
            'blk_37: {
                if l162 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l85, host)?;
                    l86 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
    l163 = s_i32_0;
    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
    ops::i32_store(vm, 0, l163, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l163, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l163, 16u32, 8245922088697819764i64)?;
    ops::i32_store8(vm, 0, l163, 24u32, 109i32)?;
    ops::i32_store8(vm, 0, l163, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l163, 26u32, 116i32)?;
    ops::i32_store8(vm, 0, l163, 27u32, 105i32)?;
    ops::i32_store8(vm, 0, l163, 28u32, 111i32)?;
    ops::i32_store8(vm, 0, l163, 29u32, 110i32)?;
    l164 = l163;
    l165 = l79;
    l166 = l86;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l165, l166, host)?;
    l167 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l164, host)?;
    l168 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l167, l168, host)?;
    'blk_38: {
        if s_i32_0 != 0 {
            l169 = 0i32;
            return Ok(l169);
        } else {
        }
    }
    l170 = 0i64;
    'blk_39: {
        'blk_40: loop {
            vm.deduct_1(host)?;
            l171 = l170;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l164, host)?;
            l172 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l171, l172, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_39;
            }
            l173 = l78;
            l174 = l86;
            l175 = l170;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l174, l175, host)?;
            l176 = s_i64_0;
            l177 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l173, l176, l177, host)?;
            l178 = s_i32_0;
            l179 = l164;
            l180 = l170;
            l181 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l179, l180, l181, host)?;
            l182 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l178, l182, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            'blk_41: {
                if s_i32_0 != 0 {
                    l183 = 0i32;
                    return Ok(l183);
                } else {
                }
            }
            l184 = l170;
            l185 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l184, l185, host)?;
            l170 = s_i64_0;
            continue 'blk_40;
            break 'blk_40;
        }
    }
    l186 = 1i32;
    return Ok(l186);
    }

    #[inline(never)]
    pub fn f_54e5332ccf08(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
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
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 74i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 58i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 58i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l11, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l11, 56u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l11, 64u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l11, 72u32, 110i32)?;
            ops::i32_store8(vm, 0, l11, 73u32, 116i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l5)?;
            ops::i32_store(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = l0;
    l17 = l1;
    l18 = 1114112i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l16, l17, l21, host)?;
    l22 = s_i32_0;
    l23 = 1114372i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l26, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l27 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l33, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l33, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l33, 48u32, 7809649008907480096i64)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l34, host)?;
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
    l38 = l1;
    l39 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l38, l39, host)?;
    l40 = s_i64_0;
    l41 = l1;
    l42 = 4i64;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l41, l42, host)?;
    l43 = s_i64_0;
    l44 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l43, l44, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l45 = l0;
            l46 = l40;
            l47 = 1114112i64;
            l48 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l45, l46, l50, host)?;
            l51 = s_i32_0;
            l52 = 1114374i64;
            l53 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l51, l55, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l56 = l0;
            l57 = l1;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l56, l57, host)?;
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                    l59 = s_i32_0;
                    l60 = 1114376i64;
                    l61 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l59, l63, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l64 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 57i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l70, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l70, 40u32, 7809649008907480096i64)?;
                    ops::i64_store(vm, 0, l70, 48u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l70, 56u32, 116i32)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l71, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, l64)?;
                    ops::i32_store(vm, 0, l73, 4u32, l69)?;
                    ops::i32_store(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    return Ok(l74);
                } else {
                }
            }
            l75 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
            l76 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l58, 16u32)?;
            l77 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l75)?;
            ops::i32_store(vm, 0, l82, 4u32, l79)?;
            ops::i32_store(vm, 0, l82, 8u32, l81)?;
            l83 = l82;
            return Ok(l83);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, 32i64, host)?;
    l84 = s_i32_0;
    l85 = l40;
    l86 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            l87 = l85;
            l88 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l87, l88, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            l89 = l0;
            l90 = l85;
            l91 = 1114112i64;
            l92 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l89, l90, l94, host)?;
            l95 = s_i32_0;
            l96 = l95;
            l97 = 1114373i64;
            l98 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i64_store(vm, 0, l99, 0u32, l97)?;
            ops::i64_store(vm, 0, l99, 8u32, l98)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l96, l100, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l101 = l85;
                    l102 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l101, l102, host)?;
                    l85 = s_i64_0;
                    l86 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            l103 = l95;
            l104 = 1114367i64;
            l105 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i64_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l103, l107, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l108 = l85;
                    l109 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l108, l109, host)?;
                    l110 = s_i64_0;
                    l111 = l110;
                    l112 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l111, l112, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l113 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                            l115 = l114;
                            l116 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, l115)?;
                            ops::i64_store(vm, 0, l117, 8u32, l116)?;
                            l118 = l117;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 58i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 42i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 42i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l119, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l119, 24u32, 2320819672387372064i64)?;
                            ops::i64_store(vm, 0, l119, 32u32, 7575166106581824357i64)?;
                            ops::i64_store(vm, 0, l119, 40u32, 7956016061203816558i64)?;
                            ops::i64_store(vm, 0, l119, 48u32, 8243122689106009447i64)?;
                            ops::i32_store8(vm, 0, l119, 56u32, 97i32)?;
                            ops::i32_store8(vm, 0, l119, 57u32, 108i32)?;
                            l120 = l119;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l120, host)?;
                            l121 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store(vm, 0, l122, 0u32, l113)?;
                            ops::i32_store(vm, 0, l122, 4u32, l118)?;
                            ops::i32_store(vm, 0, l122, 8u32, l121)?;
                            l123 = l122;
                            return Ok(l123);
                        } else {
                        }
                    }
                    l124 = l84;
                    l125 = l0;
                    l126 = l110;
                    l127 = 1114112i64;
                    l128 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l129 = s_i32_0;
                    ops::i64_store(vm, 0, l129, 0u32, l127)?;
                    ops::i64_store(vm, 0, l129, 8u32, l128)?;
                    l130 = l129;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l125, l126, l130, host)?;
                    l131 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l124, l131, host)?;
                    l132 = l110;
                    l133 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l132, l133, host)?;
                    l85 = s_i64_0;
                } else {
                    l134 = l84;
                    l135 = l95;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l134, l135, host)?;
                    l136 = l85;
                    l137 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l136, l137, host)?;
                    l85 = s_i64_0;
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l86, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l138 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l139 = s_i32_0;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            l140 = l139;
            l141 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i32_store(vm, 0, l142, 0u32, l140)?;
            ops::i64_store(vm, 0, l142, 8u32, l141)?;
            l143 = l142;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 50i32, host)?;
            l144 = s_i32_0;
            ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
            ops::i32_store(vm, 0, l144, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l144, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l144, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l144, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l144, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l144, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l144, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l144, 49u32, 116i32)?;
            l145 = l144;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l145, host)?;
            l146 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l147 = s_i32_0;
            ops::i32_store(vm, 0, l147, 0u32, l138)?;
            ops::i32_store(vm, 0, l147, 4u32, l143)?;
            ops::i32_store(vm, 0, l147, 8u32, l146)?;
            l148 = l147;
            return Ok(l148);
        } else {
        }
    }
    l149 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l84, host)?;
    l150 = s_i32_0;
    l151 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l152 = s_i32_0;
    ops::i32_store(vm, 0, l152, 0u32, l150)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l152, 8u32, l151)?;
    l153 = l152;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l154 = s_i32_0;
    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
    ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
    l155 = l154;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l156 = s_i32_0;
    ops::i32_store(vm, 0, l156, 0u32, l149)?;
    ops::i32_store(vm, 0, l156, 4u32, l153)?;
    ops::i32_store(vm, 0, l156, 8u32, l155)?;
    l157 = l156;
    return Ok(l157);
    }

    #[inline(never)]
    pub fn f_1cf6b440adf6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    l5 = l0;
    l6 = 0i64;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l5, l6, l10, host)?;
    l11 = s_i32_0;
    l12 = 1114372i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l15, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l16 = 0i32;
            return Ok(l16);
        } else {
        }
    }
    l17 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l18 = l17;
            l19 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l20 = l0;
            l21 = l17;
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l20, l21, l25, host)?;
            l26 = s_i32_0;
            l27 = l26;
            l28 = 1114367i64;
            l29 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l27, l31, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l32 = l17;
                    l33 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l32, l33, host)?;
                    l17 = s_i64_0;
                    l34 = l17;
                    l35 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l34, l35, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l36 = 0i32;
                            return Ok(l36);
                        } else {
                        }
                    }
                } else {
                    l37 = l26;
                    l38 = 1114373i64;
                    l39 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l37, l41, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l42 = l17;
                            l43 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l42, l43, host)?;
                            l44 = s_i64_0;
                            l45 = l1;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l44, l45, host)?;
                            l46 = s_i32_0;
                            return Ok(l46);
                        } else {
                            l47 = l17;
                            l48 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l47, l48, host)?;
                            l17 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l49 = 0i32;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_f790510bb3b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_4: {
                l9 = l8;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
                l10 = s_i32_0;
                l11 = 1114111i64;
                l12 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l13 = s_i32_0;
                ops::i64_store(vm, 0, l13, 0u32, l11)?;
                ops::i64_store(vm, 0, l13, 8u32, l12)?;
                l14 = l13;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l14, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l15 = 0i32;
                        return Ok(l15);
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l16 = 1i32;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_229d4e823d6c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 6i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    l5 = l0;
    l6 = 0i64;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l5, l6, l10, host)?;
    l11 = s_i32_0;
    l12 = 1114372i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l15, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            l16 = l0;
            l17 = 1i64;
            l18 = 1114112i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l16, l17, l21, host)?;
            l22 = s_i32_0;
            l23 = 1114374i64;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l26, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l27 = l0;
                    l28 = 2i64;
                    l29 = 1114112i64;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l27, l28, l32, host)?;
                    l33 = s_i32_0;
                    l34 = 1114392i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l33, l37, host)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l38 = l0;
                            l39 = 3i64;
                            l40 = 1114112i64;
                            l41 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i64_store(vm, 0, l42, 0u32, l40)?;
                            ops::i64_store(vm, 0, l42, 8u32, l41)?;
                            l43 = l42;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l38, l39, l43, host)?;
                            l44 = s_i32_0;
                            l45 = 1114375i64;
                            l46 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l44, l48, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l49 = 0i32;
            return Ok(l49);
        } else {
        }
    }
    l50 = 4i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            l51 = l50;
            l52 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l51, l52, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            l53 = l0;
            l54 = l50;
            l55 = 1114112i64;
            l56 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l53, l54, l58, host)?;
            l59 = s_i32_0;
            l60 = l59;
            l61 = 1114373i64;
            l62 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i64_store(vm, 0, l63, 0u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l60, l64, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l65 = l50;
                    l66 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l65, l66, host)?;
                    l67 = s_i64_0;
                    l68 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l67, l68, host)?;
                    l69 = s_i32_0;
                    return Ok(l69);
                } else {
                }
            }
            l70 = l50;
            l71 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l70, l71, host)?;
            l50 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l72 = 0i32;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_e456e0ec2575(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 647i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 1937i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l10, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    l13 = 256i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l16, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l17 = l0;
            l18 = 260i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l21, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l22 = l0;
                    l23 = 268i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l26, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l27 = l0;
                            l28 = 276i64;
                            l29 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l31, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l32 = l0;
                                    l33 = 279i64;
                                    l34 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    l36 = l35;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l32, l36, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l37 = l0;
                                            l38 = 307i64;
                                            l39 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                                            l41 = l40;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l37, l41, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l42 = l0;
                                                    l43 = 540i64;
                                                    l44 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l45 = s_i32_0;
                                                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                                                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                                                    l46 = l45;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, l46, host)?;
                                                    'blk_9: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l47 = l0;
                                                            l48 = 541i64;
                                                            l49 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l50 = s_i32_0;
                                                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                                                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                                                            l51 = l50;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l47, l51, host)?;
                                                            'blk_10: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l52 = l0;
                                                                    l53 = 584i64;
                                                                    l54 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                    l55 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                                                                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                                                    l56 = l55;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, l56, host)?;
                                                                    'blk_11: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l57 = l0;
                                                                            l58 = 585i64;
                                                                            l59 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l60 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                                                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                                                            l61 = l60;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l57, l61, host)?;
                                                                            vm.deduct_1(host)?;
                                                                            'blk_12: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    l62 = l0;
                                                                                    l63 = 610i64;
                                                                                    l64 = 0i64;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                    l65 = s_i32_0;
                                                                                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                                                                                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                                                                                    l66 = l65;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l62, l66, host)?;
                                                                                    'blk_13: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            l67 = l0;
                                                                                            l68 = 616i64;
                                                                                            l69 = 0i64;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                            l70 = s_i32_0;
                                                                                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                                                                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                                                                            l71 = l70;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l67, l71, host)?;
                                                                                            'blk_14: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    l72 = l0;
                                                                                                    l73 = 638i64;
                                                                                                    l74 = 0i64;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                    l75 = s_i32_0;
                                                                                                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                                                                                                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                                                                                                    l76 = l75;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l72, l76, host)?;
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
                }
            }
        }
    }
    l77 = s_i32_0;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_264747ac7e4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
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
    let mut l40: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            return Ok(l8);
        } else {
        }
    }
    l9 = l2;
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l13, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = 2512i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l19, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l20 = l14;
            l21 = 2546i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l24, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l25 = l14;
            l26 = 2580i64;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l29, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l30 = l14;
                    l31 = 2585i64;
                    l32 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, l34, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l35 = l14;
                    l36 = 2616i64;
                    l37 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l39, host)?;
                }
            }
        }
    }
    l40 = s_i32_0;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_36102cdeae01(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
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
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            l6 = 0i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l5)?;
            ops::i32_store(vm, 0, l15, 4u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    l17 = l0;
    l18 = l1;
    l19 = 1114112i64;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l17, l18, l22, host)?;
    l23 = s_i32_0;
    l24 = 1114753i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l23, l27, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = 1i32;
            l29 = 0i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            l33 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l28)?;
            ops::i32_store(vm, 0, l38, 4u32, l35)?;
            ops::i32_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    l40 = l1;
    l41 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l40, l41, host)?;
    l42 = s_i64_0;
    l43 = l42;
    l44 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l43, l44, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l45 = 2i32;
            l46 = 0i64;
            l47 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i64_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 65i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l53, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l53, 24u32, 7074430872181766483i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l53, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l53, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l53, 48u32, 8387498147775930738i64)?;
            ops::i64_store(vm, 0, l53, 56u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l53, 64u32, 49i32)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l54, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l45)?;
            ops::i32_store(vm, 0, l56, 4u32, l52)?;
            ops::i32_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    l58 = l0;
    l59 = l42;
    l60 = 1114112i64;
    l61 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l58, l59, l63, host)?;
    l64 = s_i32_0;
    l66 = 0i64;
    l67 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    l65 = l68;
    l70 = l42;
    l71 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l70, l71, host)?;
    l69 = s_i64_0;
    l72 = l64;
    l73 = 1114367i64;
    l74 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i64_store(vm, 0, l75, 0u32, l73)?;
    ops::i64_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l72, l76, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l77 = l42;
            l78 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l77, l78, host)?;
            l79 = s_i64_0;
            l80 = l79;
            l81 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l80, l81, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l82 = 2i32;
                    l83 = 0i64;
                    l84 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l85 = s_i32_0;
                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    l86 = l85;
                    l87 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 57i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l90, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l90, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l90, 32u32, 3762230149431455337i64)?;
                    ops::i64_store(vm, 0, l90, 40u32, 7306069423321784369i64)?;
                    ops::i64_store(vm, 0, l90, 48u32, 8028075836918883187i64)?;
                    ops::i32_store8(vm, 0, l90, 56u32, 110i32)?;
                    l91 = l90;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l91, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l82)?;
                    ops::i32_store(vm, 0, l93, 4u32, l89)?;
                    ops::i32_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    return Ok(l94);
                } else {
                }
            }
            l95 = l0;
            l96 = l79;
            l97 = 1114112i64;
            l98 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i64_store(vm, 0, l99, 0u32, l97)?;
            ops::i64_store(vm, 0, l99, 8u32, l98)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l95, l96, l100, host)?;
            l101 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l101, host)?;
            l65 = s_i32_0;
            l102 = l79;
            l103 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l102, l103, host)?;
            l69 = s_i64_0;
        } else {
            l104 = l64;
            l105 = 1114315i64;
            l106 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i64_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l104, l108, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l109 = l64;
                    l110 = 1114728i64;
                    l111 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i64_store(vm, 0, l112, 0u32, l110)?;
                    ops::i64_store(vm, 0, l112, 8u32, l111)?;
                    l113 = l112;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l109, l113, host)?;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l114 = 2i32;
                    l115 = 0i64;
                    l116 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l117 = s_i32_0;
                    ops::i64_store(vm, 0, l117, 0u32, l115)?;
                    ops::i64_store(vm, 0, l117, 8u32, l116)?;
                    l118 = l117;
                    l119 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, l118)?;
                    ops::i64_store(vm, 0, l120, 8u32, l119)?;
                    l121 = l120;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 76i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 60i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 60i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l122, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l122, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l122, 32u32, 8386033933479714916i64)?;
                    ops::i64_store(vm, 0, l122, 40u32, 7741533966928801135i64)?;
                    ops::i64_store(vm, 0, l122, 48u32, 7152877766753414757i64)?;
                    ops::i64_store(vm, 0, l122, 56u32, 7956013500293461536i64)?;
                    ops::i64_store(vm, 0, l122, 64u32, 8100131176265901151i64)?;
                    ops::i32_store8(vm, 0, l122, 72u32, 116i32)?;
                    ops::i32_store8(vm, 0, l122, 73u32, 105i32)?;
                    ops::i32_store8(vm, 0, l122, 74u32, 111i32)?;
                    ops::i32_store8(vm, 0, l122, 75u32, 110i32)?;
                    l123 = l122;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l123, host)?;
                    l124 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store(vm, 0, l125, 0u32, l114)?;
                    ops::i32_store(vm, 0, l125, 4u32, l121)?;
                    ops::i32_store(vm, 0, l125, 8u32, l124)?;
                    l126 = l125;
                    return Ok(l126);
                } else {
                }
            }
            l127 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l127, host)?;
            l65 = s_i32_0;
        }
    }
    l128 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l128, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l129 = 2i32;
            l130 = 0i64;
            l131 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i64_store(vm, 0, l132, 0u32, l130)?;
            ops::i64_store(vm, 0, l132, 8u32, l131)?;
            l133 = l132;
            l134 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l135 = s_i32_0;
            ops::i32_store(vm, 0, l135, 0u32, l133)?;
            ops::i64_store(vm, 0, l135, 8u32, l134)?;
            l136 = l135;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 82i32, host)?;
            l137 = s_i32_0;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 66i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 66i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l137, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l137, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l137, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l137, 40u32, 8389754633415958644i64)?;
            ops::i64_store(vm, 0, l137, 48u32, 4920499687727787552i64)?;
            ops::i64_store(vm, 0, l137, 56u32, 3900226421555882272i64)?;
            ops::i64_store(vm, 0, l137, 64u32, 7232620925712085300i64)?;
            ops::i64_store(vm, 0, l137, 72u32, 7598822069473866597i64)?;
            ops::i32_store8(vm, 0, l137, 80u32, 111i32)?;
            ops::i32_store8(vm, 0, l137, 81u32, 110i32)?;
            l138 = l137;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l138, host)?;
            l139 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, l129)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l140, 4u32, l136)?;
            ops::i32_store(vm, 0, l140, 8u32, l139)?;
            l141 = l140;
            return Ok(l141);
        } else {
        }
    }
    l142 = 0i32;
    l143 = l65;
    l144 = l69;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l143)?;
    ops::i64_store(vm, 0, l145, 8u32, l144)?;
    l146 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
    l148 = l147;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l149 = s_i32_0;
    ops::i32_store(vm, 0, l149, 0u32, l142)?;
    ops::i32_store(vm, 0, l149, 4u32, l146)?;
    ops::i32_store(vm, 0, l149, 8u32, l148)?;
    l150 = l149;
    return Ok(l150);
    }

    #[inline(never)]
    pub fn f_a12139947488(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l4 = s_i64_0;
    l5 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l5, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l6 = l3;
    l7 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
    l8 = l1;
    l9 = 1114315i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l12, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l13 = l1;
            l14 = 1114367i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l17, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l18 = l1;
                    l19 = 1114728i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l22, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_4: {
                                if l2 != 0 {
                                    l23 = l1;
                                    l24 = 1114712i64;
                                    l25 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                                    l27 = l26;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l23, l27, host)?;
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
    'blk_5: {
        if s_i32_0 != 0 {
            l28 = l3;
            l29 = 1114367i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l28, l32, host)?;
        } else {
        }
    }
    l33 = l3;
    l34 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l33, l34, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l35 = s_i32_0;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_1fead0a107bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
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
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l2, l3, l7, host)?;
    l8 = s_i32_0;
    l9 = l8;
    l10 = 1114367i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l13, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l14 = l1;
            l15 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l14, l15, host)?;
            l16 = s_i64_0;
            l17 = l16;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l0, host)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l19 = 1114112i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    l23 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l0, host)?;
                    l24 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l25, 4u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    return Ok(l26);
                } else {
                }
            }
            l27 = l0;
            l28 = l16;
            l29 = 1114112i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l27, l28, l32, host)?;
            l33 = s_i32_0;
            l34 = 1i32;
            l35 = l16;
            l36 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, l36, host)?;
            l37 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l33)?;
            ops::i32_store8(vm, 0, l38, 4u32, l34)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    l40 = l8;
    l41 = 0i32;
    l42 = l1;
    l43 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l42, l43, host)?;
    l44 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, l40)?;
    ops::i32_store8(vm, 0, l45, 4u32, l41)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    return Ok(l46);
    }

    #[inline(never)]
    pub fn f_61a57d92ec1b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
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
                s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                l7 = s_i32_0;
                l8 = l1;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l9 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                        l10 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l11 = s_i32_0;
                        ops::i32_store8(vm, 0, l11, 0u32, l9)?;
                        ops::i32_store(vm, 0, l11, 4u32, l10)?;
                        l12 = l11;
                        return Ok(l12);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l16 = s_i32_0;
    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
    ops::i32_store(vm, 0, l16, 4u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_1da61040f7c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l4 = s_i64_0;
    l5 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l5, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l6 = l3;
    l7 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
    l8 = l3;
    l9 = l1;
    l10 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, l9)?;
    ops::i32_store(vm, 0, l11, 4u32, l10)?;
    l12 = l11;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l8, l12, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l3, host)?;
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_3923289af0ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            l6 = l0;
            l7 = 1i32;
            l8 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 4u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 8u32)?;
                    l14 = s_i32_0;
                    l15 = l0;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l17, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l17, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l17, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l17, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l17, 48u32, 100i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, l15)?;
                    ops::i32_store8(vm, 0, l20, 4u32, l16)?;
                    ops::i32_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    return Ok(l21);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l22 = s_i32_0;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l23, host)?;
                    l24 = s_i32_0;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l25, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l26 = l0;
                            l27 = 0i32;
                            l28 = l24;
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
                    l31 = l0;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
                    l32 = s_i32_0;
                    l33 = l1;
                    l34 = l24;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l32, l33, l34, host)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l36 = s_i32_0;
                    vm.memory_copy(0, 0, l36, l31, 12i32, host)?;
                    ops::i32_store(vm, 0, l36, 0u32, l35)?;
                    l37 = l36;
                    l38 = l37;
                    l39 = 1i32;
                    l40 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l41, 4u32, l39)?;
                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    return Ok(l42);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_2fea6092904f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 8u32)?;
            l5 = s_i32_0;
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 57i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 2319411228337791812i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 8097862596032687976i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 2340029477534917217i64)?;
            ops::i64_store(vm, 0, l8, 40u32, 7598805550980558441i64)?;
            ops::i64_store(vm, 0, l8, 48u32, 7308332162361618031i64)?;
            ops::i32_store8(vm, 0, l8, 56u32, 100i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l6)?;
            ops::i32_store8(vm, 0, l11, 4u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l13 = s_i32_0;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
            l15 = s_i32_0;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l17 = l0;
                    l18 = 0i32;
                    l19 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, l17)?;
                    ops::i32_store8(vm, 0, l20, 4u32, l18)?;
                    ops::i32_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    return Ok(l21);
                } else {
                }
            }
            l22 = l0;
            l23 = 1i32;
            l24 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l22)?;
            ops::i32_store8(vm, 0, l25, 4u32, l23)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_bd0775b29a98(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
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
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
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
    let mut l79: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l3)?;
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
            ops::i32_store(vm, 0, l8, 0u32, l1)?;
            ops::i32_store8(vm, 0, l8, 4u32, l2)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1116051i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = l12;
    l14 = 1114753i64;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    l18 = 1114712i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 16u32, l13)?;
    ops::i32_store(vm, 0, l22, 20u32, l17)?;
    ops::i32_store(vm, 0, l22, 24u32, l21)?;
    l23 = l22;
    l24 = l0;
    l25 = l23;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l24, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l27 = s_i32_0;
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
    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
    l34 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l34, host)?;
    l35 = s_i64_0;
    l36 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l35, l36, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l37 = l34;
            l38 = 0i64;
            l39 = 1114112i64;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l37, l38, l42, host)?;
            l43 = s_i32_0;
            l44 = 1114428i64;
            l45 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i64_store(vm, 0, l46, 0u32, l44)?;
            ops::i64_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l43, l47, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    vm.deduct_1(host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l48 = s_i32_0;
            l49 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l48)?;
            ops::i32_store8(vm, 0, l54, 4u32, l49)?;
            ops::i32_store(vm, 0, l54, 8u32, l51)?;
            ops::i32_store(vm, 0, l54, 12u32, l53)?;
            l55 = l54;
            return Ok(l55);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l34, host)?;
    l56 = s_i64_0;
    l57 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l56, l57, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l58 = l34;
            l59 = 0i64;
            l60 = 1114112i64;
            l61 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l58, l59, l63, host)?;
            l64 = s_i32_0;
            l65 = 1114753i64;
            l66 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i64_store(vm, 0, l67, 0u32, l65)?;
            ops::i64_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l64, l68, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l69 = s_i32_0;
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l73, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l73, 32u32, 7886477448004968505i64)?;
            ops::i64_store(vm, 0, l73, 40u32, 8102931695414243937i64)?;
            ops::i32_store8(vm, 0, l73, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l73, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l73, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l73, 51u32, 101i32)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l74, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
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
    l78 = l34;
    l79 = 1i64;
    l80 = 1114112i64;
    l81 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    l83 = l82;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l78, l79, l83, host)?;
    l84 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l84, host)?;
    l85 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l86 = s_i32_0;
    l87 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l88 = s_i32_0;
    vm.memory_copy(0, 0, l88, l86, 12i32, host)?;
    ops::i32_store8(vm, 0, l88, 4u32, l87)?;
    l89 = l88;
    l90 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l91 = s_i32_0;
    vm.memory_copy(0, 0, l91, l89, 12i32, host)?;
    ops::i32_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    l93 = l92;
    l94 = 1i32;
    l95 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
    ops::i32_store(vm, 0, l96, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l96, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l96, 16u32, l95)?;
    l97 = l96;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    l99 = l98;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l100 = s_i32_0;
    ops::i32_store(vm, 0, l100, 0u32, l93)?;
    ops::i32_store8(vm, 0, l100, 4u32, l94)?;
    ops::i32_store(vm, 0, l100, 8u32, l97)?;
    ops::i32_store(vm, 0, l100, 12u32, l99)?;
    l101 = l100;
    return Ok(l101);
    }

    #[inline(never)]
    pub fn f_193489602924(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 5i64, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 1116051i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l7, host)?;
    l8 = l2;
    l9 = 1114729i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l12, host)?;
    l13 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = 1114315i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l19, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = l14;
            l21 = 1114367i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l24, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l25 = l14;
                    l26 = 1114728i64;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l29, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l30 = l2;
            l31 = 1114367i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l30, l34, host)?;
        } else {
        }
    }
    l35 = l2;
    l36 = l14;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l35, l36, host)?;
    l37 = l2;
    l38 = 1114712i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l37, l41, host)?;
    l42 = l2;
    l43 = 1114730i64;
    l44 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l42, l46, host)?;
    l47 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l47, l48, host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l50 = s_i32_0;
            l51 = 2i32;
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
    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
    l55 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l55, host)?;
    l56 = s_i64_0;
    l57 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l56, l57, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l58 = l55;
            l59 = 0i64;
            l60 = 1114112i64;
            l61 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l58, l59, l63, host)?;
            l64 = s_i32_0;
            l65 = 1114428i64;
            l66 = 0i64;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i64_store(vm, 0, l67, 0u32, l65)?;
            ops::i64_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l64, l68, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l69 = s_i32_0;
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            vm.deduct_1(host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, l69)?;
            ops::i32_store8(vm, 0, l73, 4u32, l70)?;
            ops::i32_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            return Ok(l74);
        } else {
        }
    }
    l75 = l55;
    l76 = 0i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l75, l76, host)?;
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
            l78 = s_i32_0;
            l79 = 1114376i64;
            l80 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i64_store(vm, 0, l81, 0u32, l79)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l78, l82, host)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l77, 16u32)?;
                    l83 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l55, host)?;
                    l84 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l83, l84, host)?;
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l85 = s_i32_0;
            l86 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l87 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l87, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l87, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l87, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l87, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l87, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l87, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l87, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l87, 51u32, 101i32)?;
            l88 = l87;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l88, host)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l85)?;
            ops::i32_store8(vm, 0, l90, 4u32, l86)?;
            ops::i32_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            return Ok(l91);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
    l92 = s_i32_0;
    l93 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
    l94 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l95 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l95, 0u32, l92)?;
    ops::i32_store8(vm, 0, l95, 4u32, l93)?;
    ops::i32_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_a2a9cb6420c5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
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
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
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
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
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
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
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
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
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
    let mut l212: i64 = 0i64;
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
    let mut l230: i64 = 0i64;
    let mut l231: i64 = 0i64;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i64 = 0i64;
    let mut l235: i64 = 0i64;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = 0i32;
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l6 = l9;
    l10 = 0i32;
    l11 = 0i32;
    l12 = 0i32;
    l14 = 1114112i64;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l13 = l16;
    l17 = 0i32;
    l18 = 0i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l19 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l20 = l18;
            l21 = l19;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l22 = l1;
            l23 = l18;
            l24 = 1114112i64;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l22, l23, l27, host)?;
            l28 = s_i32_0;
            l29 = l28;
            l30 = 1114367i64;
            l31 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l33, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l34 = l3;
                    l35 = l28;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l34, l35, host)?;
                    l36 = l18;
                    l37 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l36, l37, host)?;
                    l38 = s_i64_0;
                    l39 = l38;
                    l40 = l19;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l39, l40, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l41 = l1;
                            l42 = l38;
                            l43 = 1114112i64;
                            l44 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i64_store(vm, 0, l45, 0u32, l43)?;
                            ops::i64_store(vm, 0, l45, 8u32, l44)?;
                            l46 = l45;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l41, l42, l46, host)?;
                            l47 = s_i32_0;
                            l48 = l3;
                            l49 = l47;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l48, l49, host)?;
                            l13 = l47;
                            l17 = 1i32;
                            l50 = l38;
                            l51 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l50, l51, host)?;
                            l18 = s_i64_0;
                        } else {
                            l13 = l28;
                            l17 = 1i32;
                            l18 = l38;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if l5 != 0 {
                    l52 = l28;
                    l53 = l6;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l52, l53, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l5 = 0i32;
                            l54 = l3;
                            l55 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l54, l55, host)?;
                            l13 = l28;
                        } else {
                            l56 = l28;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l56, host)?;
                            l57 = s_i32_0;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l58, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l59 = l2;
                                    l60 = l57;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l59, l60, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l61 = l4;
                                    l62 = l57;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l61, l62, host)?;
                                    l63 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                    l4 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                                    l64 = s_i32_0;
                                    l65 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l64, l65, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            l66 = l63;
                                            return Ok(l66);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
                                    l67 = s_i32_0;
                                    l68 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l67, l68, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                            l69 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l69, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l70 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                                            l71 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l70, l71, host)?;
                                            l13 = l28;
                                            l17 = 1i32;
                                            l72 = l18;
                                            l73 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l72, l73, host)?;
                                            l18 = s_i64_0;
                                            continue 'blk_2;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l74 = l3;
                            l75 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l74, l75, host)?;
                            l13 = l28;
                        }
                    }
                    l17 = 1i32;
                    l76 = l18;
                    l77 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l76, l77, host)?;
                    l18 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_12: {
                if l10 != 0 {
                    l78 = l28;
                    l79 = 1114383i64;
                    l80 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                    l82 = l81;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l78, l82, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l10 = 0i32;
                            vm.deduct_1(host)?;
                            l83 = l3;
                            l84 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l83, l84, host)?;
                            l13 = l28;
                        } else {
                            l85 = l28;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l85, host)?;
                            l86 = s_i32_0;
                            l87 = l86;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l87, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    l88 = l2;
                                    l89 = l86;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l88, l89, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l90 = l4;
                                    l91 = l86;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l90, l91, host)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l92, 0u32)?;
                                    l4 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 4u32)?;
                                    l93 = s_i32_0;
                                    l94 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l93, l94, host)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            l95 = l92;
                                            return Ok(l95);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 4u32)?;
                                    l96 = s_i32_0;
                                    l97 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l96, l97, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l92, 8u32)?;
                                            l98 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l98, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            l99 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l92, 8u32)?;
                                            l100 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l99, l100, host)?;
                                            l13 = l28;
                                            l17 = 1i32;
                                            l101 = l18;
                                            l102 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l101, l102, host)?;
                                            l18 = s_i64_0;
                                            continue 'blk_2;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l103 = l3;
                            l104 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l103, l104, host)?;
                            l13 = l28;
                        }
                    }
                    l17 = 1i32;
                    l105 = l18;
                    l106 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l105, l106, host)?;
                    l18 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_19: {
                if l11 != 0 {
                    l107 = l28;
                    l108 = 1114373i64;
                    l109 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i64_store(vm, 0, l110, 0u32, l108)?;
                    ops::i64_store(vm, 0, l110, 8u32, l109)?;
                    l111 = l110;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l107, l111, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            l11 = 0i32;
                            l12 = 0i32;
                            l112 = l3;
                            l113 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l112, l113, host)?;
                            l13 = l28;
                        } else {
                            vm.deduct_1(host)?;
                            l114 = l28;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l114, host)?;
                            l115 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l12, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l116, host)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                            l117 = l2;
                                            l118 = l115;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l117, l118, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                            'blk_23: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l17, host)?;
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l119 = l13;
                                                            l120 = 1114728i64;
                                                            l121 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l122 = s_i32_0;
                                                            ops::i64_store(vm, 0, l122, 0u32, l120)?;
                                                            ops::i64_store(vm, 0, l122, 8u32, l121)?;
                                                            l123 = l122;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l119, l123, host)?;
                                                            'blk_25: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l124 = l13;
                                                                    l125 = 1114752i64;
                                                                    l126 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l127 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                                                    ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                                                    l128 = l127;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l124, l128, host)?;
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
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l129 = s_i32_0;
                            'blk_26: {
                                if l129 != 0 {
                                    l130 = l4;
                                    l131 = l115;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l130, l131, host)?;
                                    l132 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                                    l4 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                                    l133 = s_i32_0;
                                    l134 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l133, l134, host)?;
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            l135 = l132;
                                            return Ok(l135);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                                    l136 = s_i32_0;
                                    l137 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l136, l137, host)?;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                            l138 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l138, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            l139 = l3;
                                            s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                            l140 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l139, l140, host)?;
                                            l13 = l28;
                                            l17 = 1i32;
                                            l141 = l18;
                                            l142 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l141, l142, host)?;
                                            l18 = s_i64_0;
                                            continue 'blk_2;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l143 = l3;
                            l144 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l143, l144, host)?;
                            l13 = l28;
                        }
                    }
                    l17 = 1i32;
                    l145 = l18;
                    l146 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l145, l146, host)?;
                    l18 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l147 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l147, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                    l148 = 1114360i64;
                    l149 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l150 = s_i32_0;
                    ops::i64_store(vm, 0, l150, 0u32, l148)?;
                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                    l6 = l150;
                    vm.deduct_1(host)?;
                    l151 = l3;
                    l152 = l28;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l151, l152, host)?;
                    l13 = l28;
                } else {
                    l153 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l153, host)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            l5 = 1i32;
                            l154 = 1114363i64;
                            l155 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l156 = s_i32_0;
                            ops::i64_store(vm, 0, l156, 0u32, l154)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l156, 8u32, l155)?;
                            l6 = l156;
                            l157 = l3;
                            l158 = l28;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l157, l158, host)?;
                            l13 = l28;
                        } else {
                            l159 = l28;
                            l160 = 1114382i64;
                            l161 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l162 = s_i32_0;
                            ops::i64_store(vm, 0, l162, 0u32, l160)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l162, 8u32, l161)?;
                            l163 = l162;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l159, l163, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l10 = 1i32;
                                    l164 = l3;
                                    l165 = l28;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l164, l165, host)?;
                                    l13 = l28;
                                } else {
                                    l166 = l28;
                                    l167 = 1114372i64;
                                    l168 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l169 = s_i32_0;
                                    ops::i64_store(vm, 0, l169, 0u32, l167)?;
                                    ops::i64_store(vm, 0, l169, 8u32, l168)?;
                                    l170 = l169;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l166, l170, host)?;
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            l11 = 1i32;
                                            l171 = l1;
                                            l172 = l18;
                                            l173 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l172, l173, host)?;
                                            l174 = s_i64_0;
                                            l175 = 1114112i64;
                                            l176 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l177 = s_i32_0;
                                            ops::i64_store(vm, 0, l177, 0u32, l175)?;
                                            ops::i64_store(vm, 0, l177, 8u32, l176)?;
                                            l178 = l177;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l171, l174, l178, host)?;
                                            l179 = s_i32_0;
                                            l180 = l1;
                                            l181 = l18;
                                            l182 = 2i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l181, l182, host)?;
                                            l183 = s_i64_0;
                                            l184 = 1114112i64;
                                            l185 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l186 = s_i32_0;
                                            ops::i64_store(vm, 0, l186, 0u32, l184)?;
                                            ops::i64_store(vm, 0, l186, 8u32, l185)?;
                                            l187 = l186;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l180, l183, l187, host)?;
                                            l188 = s_i32_0;
                                            l189 = l179;
                                            l190 = 1114752i64;
                                            l191 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l192 = s_i32_0;
                                            ops::i64_store(vm, 0, l192, 0u32, l190)?;
                                            ops::i64_store(vm, 0, l192, 8u32, l191)?;
                                            l193 = l192;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l189, l193, host)?;
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l194 = l179;
                                                    l195 = 1114374i64;
                                                    l196 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l197 = s_i32_0;
                                                    ops::i64_store(vm, 0, l197, 0u32, l195)?;
                                                    ops::i64_store(vm, 0, l197, 8u32, l196)?;
                                                    l198 = l197;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l194, l198, host)?;
                                                    'blk_35: {
                                                        if s_i32_0 != 0 {
                                                            l199 = l188;
                                                            l200 = 1114752i64;
                                                            l201 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l202 = s_i32_0;
                                                            ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                                            ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                                            l203 = l202;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l199, l203, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            l12 = s_i32_0;
                                            l204 = l3;
                                            l205 = l28;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l204, l205, host)?;
                                            l13 = l28;
                                        } else {
                                            l206 = l28;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l206, host)?;
                                            l207 = s_i32_0;
                                            l208 = l207;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l208, host)?;
                                            'blk_36: {
                                                if s_i32_0 != 0 {
                                                    l209 = l2;
                                                    l210 = l207;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l209, l210, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                    'blk_37: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l17, host)?;
                                                            'blk_38: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l211 = l13;
                                                                    l212 = 1114728i64;
                                                                    l213 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l214 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l214, 0u32, l212)?;
                                                                    ops::i64_store(vm, 0, l214, 8u32, l213)?;
                                                                    l215 = l214;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l211, l215, host)?;
                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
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
                                            l216 = s_i32_0;
                                            'blk_39: {
                                                if l216 != 0 {
                                                    l217 = l4;
                                                    l218 = l207;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l217, l218, host)?;
                                                    l219 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l219, 0u32)?;
                                                    l4 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l219, 4u32)?;
                                                    l220 = s_i32_0;
                                                    l221 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l220, l221, host)?;
                                                    'blk_40: {
                                                        if s_i32_0 != 0 {
                                                            l222 = l219;
                                                            return Ok(l222);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l219, 4u32)?;
                                                    l223 = s_i32_0;
                                                    l224 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l223, l224, host)?;
                                                    'blk_41: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l219, 8u32)?;
                                                            l225 = s_i32_0;
                                                            l226 = l225;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l226, host)?;
                                                            'blk_42: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l227 = l225;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l227, host)?;
                                                                }
                                                            }
                                                            'blk_43: {
                                                                if s_i32_0 != 0 {
                                                                    l228 = l3;
                                                                    l229 = l225;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l228, l229, host)?;
                                                                    l13 = l28;
                                                                    l17 = 1i32;
                                                                    l230 = l18;
                                                                    l231 = 1i64;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l230, l231, host)?;
                                                                    l18 = s_i64_0;
                                                                    continue 'blk_2;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l232 = l3;
                                            l233 = l28;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l232, l233, host)?;
                                            l13 = l28;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l17 = 1i32;
            l234 = l18;
            l235 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l234, l235, host)?;
            l18 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l236 = l4;
    l237 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l3, host)?;
    l238 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l239 = s_i32_0;
    ops::i32_store(vm, 0, l239, 0u32, l236)?;
    ops::i32_store8(vm, 0, l239, 4u32, l237)?;
    ops::i32_store(vm, 0, l239, 8u32, l238)?;
    l240 = l239;
    return Ok(l240);
    }

    #[inline(never)]
    pub fn f_5309a1140d38_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    l5 = s_i32_0;
    l6 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l4;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l9 = s_i32_0;
    l10 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 16u32, l10)?;
    l12 = l11;
    let __t0 = l8;
    let __t1 = l9;
    let __t2 = l12;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_5309a1140d38(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5309a1140d38_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c7bb436d635d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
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
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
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
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store8(vm, 0, l10, 4u32, l5)?;
            ops::i32_store(vm, 0, l10, 8u32, l7)?;
            ops::i32_store(vm, 0, l10, 12u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l13 = s_i64_0;
    l14 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l13, l14, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l12 = s_i32_0;
    l15 = l12;
    l16 = 1116051i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l15, l19, host)?;
    l20 = l12;
    l21 = 1114729i64;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l20, l24, host)?;
    l25 = l12;
    l26 = 1114712i64;
    l27 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    l29 = l28;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l25, l29, host)?;
    l30 = l12;
    l31 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l30, l31, host)?;
    l32 = l12;
    l33 = 1114730i64;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l36 = l35;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l32, l36, host)?;
    l37 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l12, host)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l37, l38, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
            l40 = s_i32_0;
            l41 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l40)?;
            ops::i32_store8(vm, 0, l45, 4u32, l41)?;
            ops::i32_store(vm, 0, l45, 8u32, l43)?;
            ops::i32_store(vm, 0, l45, 12u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
    l47 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l47, host)?;
    l48 = s_i64_0;
    l49 = l48;
    l50 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l49, l50, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l51 = l47;
            l52 = 0i64;
            l53 = 1114112i64;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l51, l52, l56, host)?;
            l57 = s_i32_0;
            l58 = 1114422i64;
            l59 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l57, l61, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l62 = l47;
                    l63 = l48;
                    l64 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l63, l64, host)?;
                    l65 = s_i64_0;
                    l66 = 1114112i64;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l62, l65, l69, host)?;
                    l70 = s_i32_0;
                    l71 = 1114423i64;
                    l72 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l70, l74, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
            l75 = s_i32_0;
            l76 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 62i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l79, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l79, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l79, 32u32, 8318823020889251897i64)?;
            ops::i64_store(vm, 0, l79, 40u32, 7791338837391581285i64)?;
            ops::i64_store(vm, 0, l79, 48u32, 7309940812554137455i64)?;
            ops::i32_store8(vm, 0, l79, 56u32, 115i32)?;
            ops::i32_store8(vm, 0, l79, 57u32, 112i32)?;
            ops::i32_store8(vm, 0, l79, 58u32, 111i32)?;
            ops::i32_store8(vm, 0, l79, 59u32, 110i32)?;
            ops::i32_store8(vm, 0, l79, 60u32, 115i32)?;
            ops::i32_store8(vm, 0, l79, 61u32, 101i32)?;
            l80 = l79;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l80, host)?;
            l81 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l75)?;
            ops::i32_store8(vm, 0, l82, 4u32, l76)?;
            ops::i32_store(vm, 0, l82, 8u32, l78)?;
            ops::i32_store(vm, 0, l82, 12u32, l81)?;
            l83 = l82;
            return Ok(l83);
        } else {
        }
    }
    l85 = l48;
    l86 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l85, l86, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l84 = s_i32_0;
    l87 = 1i64;
    l88 = l48;
    vm.deduct_1(host)?;
    l89 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l88, l89, host)?;
    l90 = s_i64_0;
    l91 = 1i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            l92 = l87;
            l93 = l90;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l92, l93, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            l94 = l47;
            l95 = l87;
            l96 = 1114112i64;
            l97 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l94, l95, l99, host)?;
            l100 = s_i32_0;
            'blk_8: {
                if l91 != 0 {
                    l101 = l100;
                    l102 = 1114424i64;
                    l103 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i64_store(vm, 0, l104, 0u32, l102)?;
                    ops::i64_store(vm, 0, l104, 8u32, l103)?;
                    l105 = l104;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l101, l105, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l106 = s_i32_0;
                            l107 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 61i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 45i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 45i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l110, 16u32, 8386658464824651349i64)?;
                            ops::i64_store(vm, 0, l110, 24u32, 3545212942387536997i64)?;
                            ops::i64_store(vm, 0, l110, 32u32, 8531350552740175922i64)?;
                            ops::i64_store(vm, 0, l110, 40u32, 7237124211627749989i64)?;
                            ops::i64_store(vm, 0, l110, 48u32, 8103501230877974629i64)?;
                            ops::i32_store8(vm, 0, l110, 56u32, 32i32)?;
                            ops::i32_store8(vm, 0, l110, 57u32, 108i32)?;
                            ops::i32_store8(vm, 0, l110, 58u32, 105i32)?;
                            ops::i32_store8(vm, 0, l110, 59u32, 115i32)?;
                            ops::i32_store8(vm, 0, l110, 60u32, 116i32)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l111, host)?;
                            l112 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store(vm, 0, l113, 0u32, l106)?;
                            ops::i32_store8(vm, 0, l113, 4u32, l107)?;
                            ops::i32_store(vm, 0, l113, 8u32, l109)?;
                            ops::i32_store(vm, 0, l113, 12u32, l112)?;
                            l114 = l113;
                            return Ok(l114);
                        } else {
                        }
                    }
                    l115 = l84;
                    l116 = l100;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l116, host)?;
                    l117 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l115, l117, host)?;
                    l91 = 0i32;
                } else {
                    l118 = l100;
                    l119 = 1114424i64;
                    l120 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l121 = s_i32_0;
                    ops::i64_store(vm, 0, l121, 0u32, l119)?;
                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                    l122 = l121;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l118, l122, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l123 = s_i32_0;
                            l124 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                            l126 = l125;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 69i32, host)?;
                            l127 = s_i32_0;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 53i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 53i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l127, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l127, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l127, 32u32, 8031151179397358963i64)?;
                            ops::i64_store(vm, 0, l127, 40u32, 8531350552740175986i64)?;
                            ops::i64_store(vm, 0, l127, 48u32, 7237124211627749989i64)?;
                            ops::i64_store(vm, 0, l127, 56u32, 8103501230877974629i64)?;
                            ops::i32_store8(vm, 0, l127, 64u32, 32i32)?;
                            ops::i32_store8(vm, 0, l127, 65u32, 108i32)?;
                            ops::i32_store8(vm, 0, l127, 66u32, 105i32)?;
                            ops::i32_store8(vm, 0, l127, 67u32, 115i32)?;
                            ops::i32_store8(vm, 0, l127, 68u32, 116i32)?;
                            l128 = l127;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l128, host)?;
                            l129 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l130 = s_i32_0;
                            ops::i32_store(vm, 0, l130, 0u32, l123)?;
                            ops::i32_store8(vm, 0, l130, 4u32, l124)?;
                            ops::i32_store(vm, 0, l130, 8u32, l126)?;
                            ops::i32_store(vm, 0, l130, 12u32, l129)?;
                            l131 = l130;
                            return Ok(l131);
                        } else {
                        }
                    }
                    l91 = 1i32;
                }
            }
            l132 = l87;
            l133 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l132, l133, host)?;
            l87 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l134 = s_i32_0;
    l135 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l84, host)?;
    l136 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
    l138 = l137;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, l134)?;
    ops::i32_store8(vm, 0, l139, 4u32, l135)?;
    ops::i32_store(vm, 0, l139, 8u32, l136)?;
    ops::i32_store(vm, 0, l139, 12u32, l138)?;
    l140 = l139;
    return Ok(l140);
    }

    #[inline(never)]
    pub fn f_f77171cd28fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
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
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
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
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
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
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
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
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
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
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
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
    let mut l228: i32 = 0i32;
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = l7;
    l9 = 1116051i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l12, host)?;
    l13 = l7;
    'blk_1: {
        if l1 != 0 {
            s_i32_0 = l2;
        } else {
            l14 = 1114712i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l13, l17, host)?;
    'blk_2: {
        if l3 != 0 {
            l18 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = l4;
            l22 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l20, l21, l22, host)?;
            l23 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l18, l23, host)?;
        } else {
            l24 = l7;
            l25 = 1114712i64;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l24, l28, host)?;
        }
    }
    'blk_3: {
        if l5 != 0 {
            l29 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = l6;
            l33 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l31, l32, l33, host)?;
            l34 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l29, l34, host)?;
        } else {
            l35 = l7;
            l36 = 1114712i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l35, l39, host)?;
        }
    }
    l40 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    l41 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l40, l41, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
            l43 = s_i32_0;
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l43)?;
            ops::i32_store8(vm, 0, l48, 4u32, l44)?;
            ops::i32_store(vm, 0, l48, 8u32, l46)?;
            ops::i32_store(vm, 0, l48, 12u32, l47)?;
            l49 = l48;
            return Ok(l49);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
    l50 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l50, host)?;
    l51 = s_i64_0;
    l52 = l51;
    l53 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l52, l53, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l54 = l50;
            l55 = 0i64;
            l56 = 1114112i64;
            l57 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l54, l55, l59, host)?;
            l60 = s_i32_0;
            l61 = 1114422i64;
            l62 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i64_store(vm, 0, l63, 0u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l60, l64, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l65 = l50;
                    l66 = l51;
                    l67 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l66, l67, host)?;
                    l68 = s_i64_0;
                    l69 = 1114112i64;
                    l70 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    vm.deduct_1(host)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l65, l68, l72, host)?;
                    l73 = s_i32_0;
                    l74 = 1114423i64;
                    l75 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i64_store(vm, 0, l76, 0u32, l74)?;
                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l73, l77, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
            l78 = s_i32_0;
            l79 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 7308339893509562425i64)?;
            ops::i64_store(vm, 0, l82, 40u32, 8223706451813953824i64)?;
            ops::i32_store8(vm, 0, l82, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l82, 49u32, 115i32)?;
            ops::i32_store8(vm, 0, l82, 50u32, 112i32)?;
            ops::i32_store8(vm, 0, l82, 51u32, 111i32)?;
            ops::i32_store8(vm, 0, l82, 52u32, 110i32)?;
            ops::i32_store8(vm, 0, l82, 53u32, 115i32)?;
            ops::i32_store8(vm, 0, l82, 54u32, 101i32)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l83, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l78)?;
            ops::i32_store8(vm, 0, l85, 4u32, l79)?;
            ops::i32_store(vm, 0, l85, 8u32, l81)?;
            ops::i32_store(vm, 0, l85, 12u32, l84)?;
            l86 = l85;
            return Ok(l86);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l87 = s_i32_0;
    l88 = 1i64;
    l89 = l51;
    l90 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l89, l90, host)?;
    l91 = s_i64_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            l92 = l88;
            l93 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l92, l93, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_8;
            }
            l94 = l50;
            l95 = l88;
            l96 = 1114112i64;
            l97 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l94, l95, l99, host)?;
            l100 = s_i32_0;
            l101 = 1114729i64;
            l102 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i64_store(vm, 0, l103, 0u32, l101)?;
            ops::i64_store(vm, 0, l103, 8u32, l102)?;
            l104 = l103;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l100, l104, host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                    l105 = s_i32_0;
                    l106 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l107 = s_i32_0;
                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                    l108 = l107;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
                    l109 = s_i32_0;
                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                    ops::i32_store(vm, 0, l109, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l109, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l109, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l109, 24u32, 2321378241474151456i64)?;
                    ops::i64_store(vm, 0, l109, 32u32, 7575166089654006388i64)?;
                    ops::i32_store8(vm, 0, l109, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l109, 41u32, 101i32)?;
                    ops::i32_store8(vm, 0, l109, 42u32, 109i32)?;
                    l110 = l109;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l110, host)?;
                    l111 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, l105)?;
                    ops::i32_store8(vm, 0, l112, 4u32, l106)?;
                    ops::i32_store(vm, 0, l112, 8u32, l108)?;
                    ops::i32_store(vm, 0, l112, 12u32, l111)?;
                    l113 = l112;
                    return Ok(l113);
                } else {
                }
            }
            l114 = l88;
            l115 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l114, l115, host)?;
            l88 = s_i64_0;
            l116 = l88;
            l117 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l116, l117, host)?;
            l118 = s_i64_0;
            l119 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l118, l119, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                    l120 = s_i32_0;
                    l121 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    l123 = l122;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                    ops::i32_store(vm, 0, l124, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l124, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l124, 16u32, 7310575174812004948i64)?;
                    ops::i64_store(vm, 0, l124, 24u32, 3977019458677121124i64)?;
                    ops::i64_store(vm, 0, l124, 32u32, 2334391211922715680i64)?;
                    ops::i32_store8(vm, 0, l124, 40u32, 105i32)?;
                    ops::i32_store8(vm, 0, l124, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l124, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l124, 43u32, 109i32)?;
                    l125 = l124;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l125, host)?;
                    l126 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store(vm, 0, l127, 0u32, l120)?;
                    ops::i32_store8(vm, 0, l127, 4u32, l121)?;
                    ops::i32_store(vm, 0, l127, 8u32, l123)?;
                    ops::i32_store(vm, 0, l127, 12u32, l126)?;
                    l128 = l127;
                    return Ok(l128);
                } else {
                }
            }
            l129 = l50;
            l130 = l88;
            l131 = 1114112i64;
            l132 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l133 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l133, 0u32, l131)?;
            ops::i64_store(vm, 0, l133, 8u32, l132)?;
            l134 = l133;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l129, l130, l134, host)?;
            l135 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l135, host)?;
            l136 = s_i32_0;
            l137 = l50;
            l138 = l88;
            l139 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l138, l139, host)?;
            l140 = s_i64_0;
            l141 = 1114112i64;
            l142 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l143 = s_i32_0;
            ops::i64_store(vm, 0, l143, 0u32, l141)?;
            ops::i64_store(vm, 0, l143, 8u32, l142)?;
            l144 = l143;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l137, l140, l144, host)?;
            l145 = s_i32_0;
            l146 = l88;
            l147 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l146, l147, host)?;
            l88 = s_i64_0;
            l148 = l88;
            l149 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l148, l149, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                    l150 = s_i32_0;
                    l151 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l152 = s_i32_0;
                    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                    ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                    l153 = l152;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 58i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                    ops::i32_store(vm, 0, l154, 4u32, 42i32)?;
                    ops::i32_store(vm, 0, l154, 8u32, 42i32)?;
                    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l154, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l154, 24u32, 8295742030033285748i64)?;
                    ops::i64_store(vm, 0, l154, 32u32, 7575182543489229429i64)?;
                    ops::i64_store(vm, 0, l154, 40u32, 3691035384780955758i64)?;
                    ops::i64_store(vm, 0, l154, 48u32, 7957702707512483897i64)?;
                    ops::i32_store8(vm, 0, l154, 56u32, 115i32)?;
                    ops::i32_store8(vm, 0, l154, 57u32, 101i32)?;
                    l155 = l154;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l155, host)?;
                    l156 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store(vm, 0, l157, 0u32, l150)?;
                    ops::i32_store8(vm, 0, l157, 4u32, l151)?;
                    ops::i32_store(vm, 0, l157, 8u32, l153)?;
                    ops::i32_store(vm, 0, l157, 12u32, l156)?;
                    l158 = l157;
                    return Ok(l158);
                } else {
                }
            }
            l159 = l50;
            l160 = l88;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l159, l160, host)?;
            l161 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l161, 8u32)?;
            l88 = s_i64_0;
            l162 = l88;
            l163 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l162, l163, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                    l164 = s_i32_0;
                    l165 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                    ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                    l167 = l166;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 57i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                    ops::i32_store(vm, 0, l168, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l168, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l168, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l168, 24u32, 8007511653881574004i64)?;
                    ops::i64_store(vm, 0, l168, 32u32, 7955925900982577762i64)?;
                    ops::i64_store(vm, 0, l168, 40u32, 4121700967133692960i64)?;
                    ops::i64_store(vm, 0, l168, 48u32, 8317708090562933280i64)?;
                    ops::i32_store8(vm, 0, l168, 56u32, 101i32)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l169, host)?;
                    l170 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, l164)?;
                    ops::i32_store8(vm, 0, l171, 4u32, l165)?;
                    ops::i32_store(vm, 0, l171, 8u32, l167)?;
                    ops::i32_store(vm, 0, l171, 12u32, l170)?;
                    l172 = l171;
                    return Ok(l172);
                } else {
                }
            }
            l173 = l50;
            l174 = l88;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l173, l174, host)?;
            vm.deduct_1(host)?;
            l175 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l175, 8u32)?;
            l88 = s_i64_0;
            l176 = l88;
            l177 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l176, l177, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l178 = l50;
                    l179 = l88;
                    l180 = 1114112i64;
                    l181 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l182 = s_i32_0;
                    ops::i64_store(vm, 0, l182, 0u32, l180)?;
                    ops::i64_store(vm, 0, l182, 8u32, l181)?;
                    l183 = l182;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l178, l179, l183, host)?;
                    l184 = s_i32_0;
                    l185 = 1114730i64;
                    l186 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l187 = s_i32_0;
                    ops::i64_store(vm, 0, l187, 0u32, l185)?;
                    ops::i64_store(vm, 0, l187, 8u32, l186)?;
                    l188 = l187;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l184, l188, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                    l189 = s_i32_0;
                    l190 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l191 = s_i32_0;
                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                    l192 = l191;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l193 = s_i32_0;
                    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                    ops::i32_store(vm, 0, l193, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l193, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l193, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l193, 24u32, 7142770793022251844i64)?;
                    ops::i64_store(vm, 0, l193, 32u32, 8367801831567617900i64)?;
                    ops::i64_store(vm, 0, l193, 40u32, 8388271400937351538i64)?;
                    ops::i32_store8(vm, 0, l193, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l193, 49u32, 109i32)?;
                    l194 = l193;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l194, host)?;
                    l195 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l196 = s_i32_0;
                    ops::i32_store(vm, 0, l196, 0u32, l189)?;
                    ops::i32_store8(vm, 0, l196, 4u32, l190)?;
                    ops::i32_store(vm, 0, l196, 8u32, l192)?;
                    ops::i32_store(vm, 0, l196, 12u32, l195)?;
                    l197 = l196;
                    return Ok(l197);
                } else {
                }
            }
            l198 = l88;
            l199 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l198, l199, host)?;
            l88 = s_i64_0;
            l200 = l87;
            l201 = l136;
            l202 = l145;
            s_i32_0 = ops::i32_load(vm, 0, l161, 0u32)?;
            l203 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
            l204 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l205 = s_i32_0;
            ops::i32_store(vm, 0, l205, 0u32, l201)?;
            ops::i32_store(vm, 0, l205, 4u32, l202)?;
            ops::i32_store(vm, 0, l205, 8u32, l203)?;
            ops::i32_store(vm, 0, l205, 12u32, l204)?;
            l206 = l205;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l200, l206, host)?;
            l207 = l88;
            l208 = l91;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l207, l208, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l209 = l50;
                    l210 = l88;
                    l211 = 1114112i64;
                    l212 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l213 = s_i32_0;
                    ops::i64_store(vm, 0, l213, 0u32, l211)?;
                    ops::i64_store(vm, 0, l213, 8u32, l212)?;
                    l214 = l213;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l209, l210, l214, host)?;
                    l215 = s_i32_0;
                    l216 = 1114424i64;
                    l217 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l218 = s_i32_0;
                    ops::i64_store(vm, 0, l218, 0u32, l216)?;
                    ops::i64_store(vm, 0, l218, 8u32, l217)?;
                    l219 = l218;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l215, l219, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                            l220 = s_i32_0;
                            l221 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l222 = s_i32_0;
                            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                            ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                            l223 = l222;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
                            l224 = s_i32_0;
                            ops::i32_store(vm, 0, l224, 0u32, ops::i32_add(l224, 16i32))?;
                            ops::i32_store(vm, 0, l224, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l224, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l224, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l224, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l224, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l224, 32u32, 2336916743122085218i64)?;
                            ops::i64_store(vm, 0, l224, 40u32, 7575166089654006388i64)?;
                            ops::i32_store8(vm, 0, l224, 48u32, 116i32)?;
                            ops::i32_store8(vm, 0, l224, 49u32, 101i32)?;
                            ops::i32_store8(vm, 0, l224, 50u32, 109i32)?;
                            ops::i32_store8(vm, 0, l224, 51u32, 115i32)?;
                            l225 = l224;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l225, host)?;
                            l226 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l227 = s_i32_0;
                            ops::i32_store(vm, 0, l227, 0u32, l220)?;
                            ops::i32_store8(vm, 0, l227, 4u32, l221)?;
                            ops::i32_store(vm, 0, l227, 8u32, l223)?;
                            ops::i32_store(vm, 0, l227, 12u32, l226)?;
                            l228 = l227;
                            return Ok(l228);
                        } else {
                        }
                    }
                    l229 = l88;
                    l230 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l229, l230, host)?;
                    l88 = s_i64_0;
                } else {
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l231 = s_i32_0;
    l232 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l87, host)?;
    vm.deduct_1(host)?;
    l233 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l234 = s_i32_0;
    ops::i32_store(vm, 0, l234, 0u32, ops::i32_add(l234, 16i32))?;
    ops::i32_store(vm, 0, l234, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l234, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l234, 12u32, 1i32)?;
    l235 = l234;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l236 = s_i32_0;
    ops::i32_store(vm, 0, l236, 0u32, l231)?;
    ops::i32_store8(vm, 0, l236, 4u32, l232)?;
    ops::i32_store(vm, 0, l236, 8u32, l233)?;
    ops::i32_store(vm, 0, l236, 12u32, l235)?;
    l237 = l236;
    return Ok(l237);
    }

    #[inline(never)]
    pub fn f_96ce7c9017ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 1i32;
    l4 = 1114758i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    l8 = 1i32;
    l9 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 0i32;
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l2, l3, l7, l8, l10, l11, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            l19 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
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
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l23 = s_i32_0;
    l24 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
    l25 = s_i64_0;
    l26 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l23)?;
    ops::i32_store8(vm, 0, l30, 4u32, l24)?;
    ops::i32_store8(vm, 0, l30, 5u32, l27)?;
    ops::i32_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_519b89ba973a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    l5 = 1i32;
    l6 = l1;
    l7 = 1i32;
    l8 = l2;
    l9 = 1i32;
    l10 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, l6, l7, l8, l9, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store8(vm, 0, l16, 5u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l18 = s_i32_0;
    l19 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_0, host)?;
    l20 = s_i64_0;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l20, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    l24 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, l18)?;
    ops::i32_store8(vm, 0, l25, 4u32, l19)?;
    ops::i32_store8(vm, 0, l25, 5u32, l22)?;
    ops::i32_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_2f179b64fece(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = 1i32;
    l5 = 1114696i64;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    l9 = 1i32;
    l10 = l1;
    l11 = 1i32;
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, l8, l9, l10, l11, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l15 = l14;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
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
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                l28 = s_i32_0;
                l29 = l14;
                l30 = 1i32;
                l31 = 1114722i64;
                l32 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l33 = s_i32_0;
                ops::i64_store(vm, 0, l33, 0u32, l31)?;
                ops::i64_store(vm, 0, l33, 8u32, l32)?;
                l34 = l33;
                l35 = 1i32;
                l36 = l28;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l36, host)?;
                l37 = s_i32_0;
                l38 = 0i32;
                l39 = 1114112i64;
                l40 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l41 = s_i32_0;
                ops::i64_store(vm, 0, l41, 0u32, l39)?;
                ops::i64_store(vm, 0, l41, 8u32, l40)?;
                l42 = l41;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l29, l30, l34, l35, l37, l38, l42, host)?;
                l43 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l44 = l14;
                        l45 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l46 = s_i32_0;
                        ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                        ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                        l47 = l46;
                        s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                        l48 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l49 = s_i32_0;
                        ops::i32_store(vm, 0, l49, 0u32, l44)?;
                        ops::i32_store8(vm, 0, l49, 4u32, l45)?;
                        ops::i32_store(vm, 0, l49, 8u32, l47)?;
                        ops::i32_store(vm, 0, l49, 12u32, l48)?;
                        l50 = l49;
                        return Ok(l50);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                l51 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                l52 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                l53 = s_i32_0;
                l54 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l54, l53) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l52, ops::i32_mul(l54, 4i32)), 0u32)?;
                        l55 = s_i32_0;
                        'blk_8: {
                            l56 = l22;
                            l57 = l28;
                            s_i32_0 = ops::i32_load(vm, 0, l55, 12u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, l57)?;
                            ops::i32_store(vm, 0, l59, 4u32, l58)?;
                            l60 = l59;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l56, l60, host)?;
                        }
                        l54 = ops::i32_add(l54, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l26 = ops::i32_add(l26, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l61 = l14;
    l62 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l22, host)?;
    l63 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l66 = s_i32_0;
    ops::i32_store(vm, 0, l66, 0u32, l61)?;
    ops::i32_store8(vm, 0, l66, 4u32, l62)?;
    ops::i32_store(vm, 0, l66, 8u32, l63)?;
    ops::i32_store(vm, 0, l66, 12u32, l65)?;
    l67 = l66;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_053e14b3b6fa_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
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
    let mut l72: i32 = 0i32;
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
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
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
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l11 = l8;
                    l12 = 0i32;
                    l13 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l15, 4u32, l12)?;
                    ops::i32_store8(vm, 0, l15, 5u32, l13)?;
                    ops::i32_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
            l17 = s_i32_0;
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
                    l19 = s_i64_0;
                    l20 = 3i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l19, l20, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                            l21 = s_i32_0;
                            l22 = 0i64;
                            l23 = 1114112i64;
                            l24 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            l26 = l25;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l21, l22, l26, host)?;
                            l27 = s_i32_0;
                            l28 = 1114698i64;
                            l29 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l27, l31, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                                    l32 = s_i32_0;
                                    l33 = 1i64;
                                    l34 = 1114112i64;
                                    l35 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l36 = s_i32_0;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    l37 = l36;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l32, l33, l37, host)?;
                                    l38 = s_i32_0;
                                    l39 = 1114727i64;
                                    l40 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                    l42 = l41;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l38, l42, host)?;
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
                            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                            l43 = s_i32_0;
                            l44 = 2i64;
                            l45 = 1114112i64;
                            l46 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l43, l44, l48, host)?;
                            l49 = s_i32_0;
                            l50 = l2;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l49, l50, host)?;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l51 = s_i32_0;
                    'blk_8: {
                        if l51 != 0 {
                            l52 = l8;
                            l53 = 1i32;
                            l54 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                            l56 = l55;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, l52)?;
                            ops::i32_store8(vm, 0, l57, 4u32, l53)?;
                            ops::i32_store8(vm, 0, l57, 5u32, l54)?;
                            ops::i32_store(vm, 0, l57, 8u32, l56)?;
                            l58 = l57;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_9: {
                if l3 != 0 {
                    l59 = l8;
                    l60 = 1114698i64;
                    l61 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    l64 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l64, host)?;
                    l65 = s_i32_0;
                    l66 = l2;
                    let __t0 = l59;
                    let __t1 = l63;
                    let __t2 = l65;
                    let __t3 = l66;
                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 10usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            l67 = l8;
            l68 = 1i32;
            l69 = 1114698i64;
            l70 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i64_store(vm, 0, l71, 0u32, l69)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            l73 = 1i32;
            l74 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l74, host)?;
            l75 = s_i32_0;
            l76 = 0i32;
            l77 = 1114112i64;
            l78 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i64_store(vm, 0, l79, 0u32, l77)?;
            ops::i64_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l67, l68, l72, l73, l75, l76, l80, host)?;
            l81 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l81, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l82 = l8;
                    l83 = 0i32;
                    l84 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l81, 12u32)?;
                    l85 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, l82)?;
                    ops::i32_store8(vm, 0, l86, 4u32, l83)?;
                    ops::i32_store8(vm, 0, l86, 5u32, l84)?;
                    ops::i32_store(vm, 0, l86, 8u32, l85)?;
                    l87 = l86;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l87));
                } else {
                }
            }
            l88 = l8;
            l89 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
            l90 = s_i64_0;
            l91 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l90, l91, host)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, l88)?;
            ops::i32_store8(vm, 0, l95, 4u32, l89)?;
            ops::i32_store8(vm, 0, l95, 5u32, l92)?;
            ops::i32_store(vm, 0, l95, 8u32, l94)?;
            l96 = l95;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l96));
        } else {
        }
    }
    'blk_11: {
        if l3 != 0 {
            l97 = l0;
            l98 = 1114698i64;
            l99 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i64_store(vm, 0, l100, 0u32, l98)?;
            ops::i64_store(vm, 0, l100, 8u32, l99)?;
            l101 = l100;
            l102 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l102, host)?;
            l103 = s_i32_0;
            l104 = l2;
            let __t4 = l97;
            let __t5 = l101;
            let __t6 = l103;
            let __t7 = l104;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 10usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    l105 = l0;
    l106 = 1i32;
    l107 = 1114698i64;
    l108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i64_store(vm, 0, l109, 0u32, l107)?;
    ops::i64_store(vm, 0, l109, 8u32, l108)?;
    l110 = l109;
    l111 = 1i32;
    l112 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l112, host)?;
    l113 = s_i32_0;
    l114 = 0i32;
    l115 = 1114112i64;
    l116 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l117 = s_i32_0;
    ops::i64_store(vm, 0, l117, 0u32, l115)?;
    ops::i64_store(vm, 0, l117, 8u32, l116)?;
    l118 = l117;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l105, l106, l110, l111, l113, l114, l118, host)?;
    l119 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
            l120 = s_i32_0;
            l121 = 0i32;
            l122 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l119, 12u32)?;
            l123 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, l120)?;
            ops::i32_store8(vm, 0, l124, 4u32, l121)?;
            ops::i32_store8(vm, 0, l124, 5u32, l122)?;
            ops::i32_store(vm, 0, l124, 8u32, l123)?;
            l125 = l124;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l125));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
    l126 = s_i32_0;
    l127 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
    l128 = s_i64_0;
    l129 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l128, l129, host)?;
    l130 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    l132 = l131;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l133 = s_i32_0;
    ops::i32_store(vm, 0, l133, 0u32, l126)?;
    ops::i32_store8(vm, 0, l133, 4u32, l127)?;
    ops::i32_store8(vm, 0, l133, 5u32, l130)?;
    ops::i32_store(vm, 0, l133, 8u32, l132)?;
    l134 = l133;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l134));
    }

    #[inline(never)]
    pub fn f_053e14b3b6fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_053e14b3b6fa_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_608e7c575634(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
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
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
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
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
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
    let mut l215: i64 = 0i64;
    let mut l216: i64 = 0i64;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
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
    let mut l255: i64 = 0i64;
    let mut l256: i64 = 0i64;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i64 = 0i64;
    let mut l260: i64 = 0i64;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i64 = 0i64;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i64 = 0i64;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i64 = 0i64;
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
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l0;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l16, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l15, l17, host)?;
    l19 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 16u32, l20)?;
    l18 = l21;
    l22 = 0i64;
    l23 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l24 = l22;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l14, host)?;
            l25 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l24, l25, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l26 = l22;
            l27 = l26;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l14, host)?;
            l28 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l27, l28, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l29 = 1i32;
                    l30 = l14;
                    l31 = l26;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l30, l31, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l29)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    s_i32_0 = l33;
                } else {
                    l34 = 0i32;
                    l35 = 0i64;
                    l36 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l34)?;
                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                    s_i32_0 = l39;
                }
            }
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                } else {
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            l46 = l22;
            l47 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l46, l47, host)?;
            l22 = s_i64_0;
            l48 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l48, host)?;
            l49 = s_i32_0;
            l50 = l23;
            l51 = 1i32;
            l52 = 1114697i64;
            l53 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            l56 = 1i32;
            l57 = l49;
            l58 = 0i32;
            l59 = 1114112i64;
            l60 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l50, l51, l55, l56, l57, l58, l62, host)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l64 = l23;
                    l65 = 0i32;
                    l66 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l64)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l65)?;
                    ops::i32_store8(vm, 0, l68, 5u32, l66)?;
                    ops::i32_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    return Ok(l69);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
            l70 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
            l72 = s_i32_0;
            l73 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l73, l72) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l71, ops::i32_mul(l73, 4i32)), 0u32)?;
                    l74 = s_i32_0;
                    'blk_9: {
                        s_i32_0 = ops::i32_load(vm, 0, l74, 12u32)?;
                        l75 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l75, host)?;
                        l76 = s_i32_0;
                        l77 = l76;
                        l78 = l13;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l77, l78, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l79 = l23;
                                l80 = 1i32;
                                l81 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l82 = s_i32_0;
                                ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                l83 = l82;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l84 = s_i32_0;
                                ops::i32_store(vm, 0, l84, 0u32, l79)?;
                                ops::i32_store8(vm, 0, l84, 4u32, l80)?;
                                ops::i32_store8(vm, 0, l84, 5u32, l81)?;
                                ops::i32_store(vm, 0, l84, 8u32, l83)?;
                                l85 = l84;
                                return Ok(l85);
                            } else {
                            }
                        }
                        l86 = l18;
                        l87 = l76;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l86, l87, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_11: {
                            if s_i32_0 != 0 {
                                l88 = l18;
                                l89 = l76;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l88, l89, host)?;
                                l18 = s_i32_0;
                                l90 = l14;
                                l91 = l76;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l90, l91, host)?;
                            } else {
                            }
                        }
                    }
                    l73 = ops::i32_add(l73, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l92 = l23;
            l93 = 1i32;
            l94 = 1114697i64;
            l95 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            l97 = l96;
            l98 = 0i32;
            l99 = 1114112i64;
            l100 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i64_store(vm, 0, l101, 0u32, l99)?;
            ops::i64_store(vm, 0, l101, 8u32, l100)?;
            l102 = l101;
            l103 = 1i32;
            l104 = l49;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l92, l93, l97, l98, l102, l103, l104, host)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l106 = l23;
                    l107 = 0i32;
                    l108 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l105, 12u32)?;
                    l109 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, l106)?;
                    ops::i32_store8(vm, 0, l110, 4u32, l107)?;
                    ops::i32_store8(vm, 0, l110, 5u32, l108)?;
                    ops::i32_store(vm, 0, l110, 8u32, l109)?;
                    vm.deduct_1(host)?;
                    l111 = l110;
                    return Ok(l111);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l105, 8u32)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
            l114 = s_i32_0;
            l115 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l115, l114) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l113, ops::i32_mul(l115, 4i32)), 0u32)?;
                    l116 = s_i32_0;
                    'blk_15: {
                        s_i32_0 = ops::i32_load(vm, 0, l116, 8u32)?;
                        l117 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l117, host)?;
                        l118 = s_i32_0;
                        l119 = l118;
                        l120 = l13;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l119, l120, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l121 = l23;
                                l122 = 1i32;
                                l123 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l124 = s_i32_0;
                                ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                                ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                                l125 = l124;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l126 = s_i32_0;
                                ops::i32_store(vm, 0, l126, 0u32, l121)?;
                                ops::i32_store8(vm, 0, l126, 4u32, l122)?;
                                ops::i32_store8(vm, 0, l126, 5u32, l123)?;
                                ops::i32_store(vm, 0, l126, 8u32, l125)?;
                                l127 = l126;
                                return Ok(l127);
                            } else {
                            }
                        }
                        l128 = l18;
                        l129 = l118;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l128, l129, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_17: {
                            if s_i32_0 != 0 {
                                l130 = l18;
                                l131 = l118;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l130, l131, host)?;
                                l18 = s_i32_0;
                                l132 = l14;
                                l133 = l118;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l132, l133, host)?;
                            } else {
                            }
                        }
                    }
                    l115 = ops::i32_add(l115, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            l134 = l23;
            l135 = l49;
            l136 = 1114723i64;
            l137 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l138 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l138, 0u32, l136)?;
            ops::i64_store(vm, 0, l138, 8u32, l137)?;
            l139 = l138;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l134, l135, l139, host)?;
            l140 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l140, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l141 = l23;
                    l142 = 0i32;
                    l143 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l140, 12u32)?;
                    l144 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store(vm, 0, l145, 0u32, l141)?;
                    ops::i32_store8(vm, 0, l145, 4u32, l142)?;
                    ops::i32_store8(vm, 0, l145, 5u32, l143)?;
                    ops::i32_store(vm, 0, l145, 8u32, l144)?;
                    l146 = l145;
                    return Ok(l146);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l140, 8u32)?;
            l147 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
            l148 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
            l149 = s_i32_0;
            l150 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l150, l149) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l148, ops::i32_mul(l150, 4i32)), 0u32)?;
                    l151 = s_i32_0;
                    'blk_21: {
                        l152 = l23;
                        s_i32_0 = ops::i32_load(vm, 0, l151, 0u32)?;
                        l153 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l152, l153, host)?;
                        l154 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l154, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l154, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_22: {
                            if s_i32_0 != 0 {
                                l155 = l154;
                                return Ok(l155);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l154, 5u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_23: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l151, 4u32)?;
                                l156 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l156, host)?;
                                l157 = s_i32_0;
                                l158 = l157;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l158, host)?;
                                'blk_24: {
                                    if s_i32_0 != 0 {
                                        l159 = l23;
                                        l160 = l157;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l159, l160, host)?;
                                        l161 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l161, 0u32)?;
                                        l23 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l161, 4u32)?;
                                        l162 = s_i32_0;
                                        l163 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l162, l163, host)?;
                                        'blk_25: {
                                            if s_i32_0 != 0 {
                                                l164 = l23;
                                                l165 = 0i32;
                                                l166 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l161, 8u32)?;
                                                l167 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l168 = s_i32_0;
                                                ops::i32_store(vm, 0, l168, 0u32, l164)?;
                                                ops::i32_store8(vm, 0, l168, 4u32, l165)?;
                                                ops::i32_store8(vm, 0, l168, 5u32, l166)?;
                                                ops::i32_store(vm, 0, l168, 8u32, l167)?;
                                                l169 = l168;
                                                return Ok(l169);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l161, 4u32)?;
                                        l170 = s_i32_0;
                                        l171 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l170, l171, host)?;
                                        'blk_26: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l161, 8u32)?;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, s_i32_0, host)?;
                                                l172 = s_i64_0;
                                                l173 = 1i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 22usize, l172, l173, host)?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_27: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l161, 8u32)?;
                                                l174 = s_i32_0;
                                                l175 = 0i64;
                                                l176 = 1114112i64;
                                                l177 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l178 = s_i32_0;
                                                ops::i64_store(vm, 0, l178, 0u32, l176)?;
                                                ops::i64_store(vm, 0, l178, 8u32, l177)?;
                                                l179 = l178;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l174, l175, l179, host)?;
                                                l180 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l180, host)?;
                                                l181 = s_i32_0;
                                                l182 = l181;
                                                l183 = l13;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l182, l183, host)?;
                                                'blk_28: {
                                                    if s_i32_0 != 0 {
                                                        l184 = l23;
                                                        l185 = 1i32;
                                                        l186 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l187 = s_i32_0;
                                                        ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                                                        ops::i32_store(vm, 0, l187, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l187, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                                                        l188 = l187;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                        l189 = s_i32_0;
                                                        ops::i32_store(vm, 0, l189, 0u32, l184)?;
                                                        ops::i32_store8(vm, 0, l189, 4u32, l185)?;
                                                        ops::i32_store8(vm, 0, l189, 5u32, l186)?;
                                                        ops::i32_store(vm, 0, l189, 8u32, l188)?;
                                                        l190 = l189;
                                                        return Ok(l190);
                                                    } else {
                                                    }
                                                }
                                                l191 = l18;
                                                l192 = l181;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l191, l192, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                'blk_29: {
                                                    if s_i32_0 != 0 {
                                                        l193 = l18;
                                                        l194 = l181;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l193, l194, host)?;
                                                        l18 = s_i32_0;
                                                        l195 = l14;
                                                        l196 = l181;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l195, l196, host)?;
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
                    l150 = ops::i32_add(l150, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            l197 = l23;
            l198 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
            ops::i32_store(vm, 0, l199, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l199, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l199, 16u32, l198)?;
            l200 = l199;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l197, l200, host)?;
            l201 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l201, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l201, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l202 = l23;
                    l203 = 0i32;
                    l204 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l201, 12u32)?;
                    l205 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l206 = s_i32_0;
                    ops::i32_store(vm, 0, l206, 0u32, l202)?;
                    ops::i32_store8(vm, 0, l206, 4u32, l203)?;
                    ops::i32_store8(vm, 0, l206, 5u32, l204)?;
                    ops::i32_store(vm, 0, l206, 8u32, l205)?;
                    l207 = l206;
                    return Ok(l207);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l201, 8u32)?;
            l208 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l208, 0u32)?;
            l209 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l208, 4u32)?;
            l210 = s_i32_0;
            l211 = 0i32;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l211, l210) != 0 {
                        break 'blk_31;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l209, ops::i32_mul(l211, 4i32)), 0u32)?;
                    l212 = s_i32_0;
                    'blk_33: {
                        l213 = l23;
                        l214 = 1i32;
                        l215 = 1114722i64;
                        l216 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l217 = s_i32_0;
                        ops::i64_store(vm, 0, l217, 0u32, l215)?;
                        ops::i64_store(vm, 0, l217, 8u32, l216)?;
                        l218 = l217;
                        l219 = 0i32;
                        l220 = 1114112i64;
                        l221 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l222 = s_i32_0;
                        ops::i64_store(vm, 0, l222, 0u32, l220)?;
                        ops::i64_store(vm, 0, l222, 8u32, l221)?;
                        l223 = l222;
                        l224 = 1i32;
                        l225 = l212;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l225, host)?;
                        l226 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l213, l214, l218, l219, l223, l224, l226, host)?;
                        l227 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l227, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l227, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                        'blk_34: {
                            if s_i32_0 != 0 {
                                l228 = l23;
                                l229 = 0i32;
                                l230 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l227, 12u32)?;
                                l231 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l232 = s_i32_0;
                                ops::i32_store(vm, 0, l232, 0u32, l228)?;
                                ops::i32_store8(vm, 0, l232, 4u32, l229)?;
                                ops::i32_store8(vm, 0, l232, 5u32, l230)?;
                                ops::i32_store(vm, 0, l232, 8u32, l231)?;
                                l233 = l232;
                                return Ok(l233);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l227, 8u32)?;
                        l234 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l234, 0u32)?;
                        l235 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l234, 4u32)?;
                        l236 = s_i32_0;
                        l237 = 0i32;
                        'blk_35: {
                            'blk_36: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l237, l236) != 0 {
                                    break 'blk_35;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l235, ops::i32_mul(l237, 4i32)), 0u32)?;
                                l238 = s_i32_0;
                                'blk_37: {
                                    s_i32_0 = ops::i32_load(vm, 0, l238, 8u32)?;
                                    l239 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l239, host)?;
                                    l240 = s_i32_0;
                                    l241 = l240;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l241, host)?;
                                    'blk_38: {
                                        if s_i32_0 != 0 {
                                            l242 = l23;
                                            l243 = l240;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l242, l243, host)?;
                                            l244 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l244, 0u32)?;
                                            l23 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l244, 4u32)?;
                                            l245 = s_i32_0;
                                            l246 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l245, l246, host)?;
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    l247 = l23;
                                                    l248 = 0i32;
                                                    l249 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l244, 8u32)?;
                                                    l250 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l251 = s_i32_0;
                                                    ops::i32_store(vm, 0, l251, 0u32, l247)?;
                                                    ops::i32_store8(vm, 0, l251, 4u32, l248)?;
                                                    ops::i32_store8(vm, 0, l251, 5u32, l249)?;
                                                    ops::i32_store(vm, 0, l251, 8u32, l250)?;
                                                    l252 = l251;
                                                    return Ok(l252);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l244, 4u32)?;
                                            l253 = s_i32_0;
                                            l254 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l253, l254, host)?;
                                            'blk_40: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l244, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, s_i32_0, host)?;
                                                    l255 = s_i64_0;
                                                    l256 = 3i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 22usize, l255, l256, host)?;
                                                    'blk_41: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l244, 8u32)?;
                                                            l257 = s_i32_0;
                                                            l258 = 0i64;
                                                            l259 = 1114112i64;
                                                            l260 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l261 = s_i32_0;
                                                            ops::i64_store(vm, 0, l261, 0u32, l259)?;
                                                            ops::i64_store(vm, 0, l261, 8u32, l260)?;
                                                            l262 = l261;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l257, l258, l262, host)?;
                                                            l263 = s_i32_0;
                                                            l264 = 1114696i64;
                                                            l265 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l266 = s_i32_0;
                                                            ops::i64_store(vm, 0, l266, 0u32, l264)?;
                                                            ops::i64_store(vm, 0, l266, 8u32, l265)?;
                                                            l267 = l266;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l263, l267, host)?;
                                                            'blk_42: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l244, 8u32)?;
                                                                    l268 = s_i32_0;
                                                                    l269 = 2i64;
                                                                    l270 = 1114112i64;
                                                                    l271 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l272 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l272, 0u32, l270)?;
                                                                    ops::i64_store(vm, 0, l272, 8u32, l271)?;
                                                                    l273 = l272;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l268, l269, l273, host)?;
                                                                    l274 = s_i32_0;
                                                                    l275 = 1114723i64;
                                                                    l276 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l277 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l277, 0u32, l275)?;
                                                                    ops::i64_store(vm, 0, l277, 8u32, l276)?;
                                                                    l278 = l277;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l274, l278, host)?;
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
                                            'blk_43: {
                                                if s_i32_0 != 0 {
                                                    l279 = l23;
                                                    l280 = l240;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l279, l280, host)?;
                                                    l281 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l281, 0u32)?;
                                                    l23 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l281, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                    'blk_44: {
                                                        if s_i32_0 != 0 {
                                                            l282 = l281;
                                                            return Ok(l282);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l281, 5u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                    'blk_45: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l244, 8u32)?;
                                                            l283 = s_i32_0;
                                                            l284 = 1i64;
                                                            l285 = 1114112i64;
                                                            l286 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l287 = s_i32_0;
                                                            ops::i64_store(vm, 0, l287, 0u32, l285)?;
                                                            ops::i64_store(vm, 0, l287, 8u32, l286)?;
                                                            l288 = l287;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l283, l284, l288, host)?;
                                                            l289 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l289, host)?;
                                                            l290 = s_i32_0;
                                                            l291 = l290;
                                                            l292 = l13;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l291, l292, host)?;
                                                            'blk_46: {
                                                                if s_i32_0 != 0 {
                                                                    l293 = l23;
                                                                    l294 = 1i32;
                                                                    l295 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l296 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l296, 0u32, ops::i32_add(l296, 16i32))?;
                                                                    ops::i32_store(vm, 0, l296, 4u32, 0i32)?;
                                                                    vm.deduct_1(host)?;
                                                                    ops::i32_store(vm, 0, l296, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l296, 12u32, 1i32)?;
                                                                    l297 = l296;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l298 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l298, 0u32, l293)?;
                                                                    ops::i32_store8(vm, 0, l298, 4u32, l294)?;
                                                                    ops::i32_store8(vm, 0, l298, 5u32, l295)?;
                                                                    ops::i32_store(vm, 0, l298, 8u32, l297)?;
                                                                    l299 = l298;
                                                                    return Ok(l299);
                                                                } else {
                                                                }
                                                            }
                                                            l300 = l18;
                                                            l301 = l290;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l300, l301, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                            'blk_47: {
                                                                if s_i32_0 != 0 {
                                                                    l302 = l18;
                                                                    l303 = l290;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l302, l303, host)?;
                                                                    l18 = s_i32_0;
                                                                    l304 = l14;
                                                                    vm.deduct_1(host)?;
                                                                    l305 = l290;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l304, l305, host)?;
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
                                l237 = ops::i32_add(l237, 1i32);
                                continue 'blk_36;
                                break 'blk_36;
                            }
                        }
                    }
                    l211 = ops::i32_add(l211, 1i32);
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l306 = l23;
    l307 = 1i32;
    l308 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l309 = s_i32_0;
    ops::i32_store(vm, 0, l309, 0u32, ops::i32_add(l309, 16i32))?;
    ops::i32_store(vm, 0, l309, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l309, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l309, 12u32, 1i32)?;
    l310 = l309;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l311 = s_i32_0;
    ops::i32_store(vm, 0, l311, 0u32, l306)?;
    ops::i32_store8(vm, 0, l311, 4u32, l307)?;
    ops::i32_store8(vm, 0, l311, 5u32, l308)?;
    ops::i32_store(vm, 0, l311, 8u32, l310)?;
    l312 = l311;
    return Ok(l312);
    }

    #[inline(never)]
    pub fn f_0f3ff4d509ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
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
    let mut l75: i64 = 0i64;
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
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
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
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i64 = 0i64;
    let mut l239: i64 = 0i64;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i64 = 0i64;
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
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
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
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l2;
    l6 = l4;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l6, host)?;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l7 = l9;
    l10 = 0i64;
    l11 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l12 = l10;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l2, host)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l12, l13, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l14 = l10;
            l15 = l14;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l2, host)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l17 = 1i32;
                    l18 = l2;
                    l19 = l14;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l17)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                } else {
                    l22 = 0i32;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l22)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = l29;
                } else {
                    l30 = 0i64;
                    l31 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            l34 = l10;
            l35 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l34, l35, host)?;
            l10 = s_i64_0;
            l36 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
            l37 = s_i32_0;
            l38 = l11;
            l39 = 1i32;
            l40 = 1114697i64;
            l41 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i64_store(vm, 0, l42, 0u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            l44 = 1i32;
            l45 = l37;
            l46 = 0i32;
            l47 = 1114112i64;
            l48 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l38, l39, l43, l44, l45, l46, l50, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l52 = l11;
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 12u32)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            l61 = s_i32_0;
            l62 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l62, l61) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 4i32)), 0u32)?;
                    l63 = s_i32_0;
                    'blk_8: {
                        s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                        l64 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l64, host)?;
                        l65 = s_i32_0;
                        l66 = l7;
                        l67 = l65;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l66, l67, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                l68 = l7;
                                l69 = l65;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l68, l69, host)?;
                                l7 = s_i32_0;
                                l70 = l2;
                                l71 = l65;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l70, l71, host)?;
                            } else {
                            }
                        }
                    }
                    l62 = ops::i32_add(l62, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l72 = l11;
            l73 = 1i32;
            l74 = 1114697i64;
            l75 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i64_store(vm, 0, l76, 0u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            l78 = 0i32;
            l79 = 1114112i64;
            l80 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i64_store(vm, 0, l81, 0u32, l79)?;
            ops::i64_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            l83 = 1i32;
            l84 = l37;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l72, l73, l77, l78, l82, l83, l84, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l86 = l11;
                    l87 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l88 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    l89 = l88;
                    s_i32_0 = ops::i32_load(vm, 0, l85, 12u32)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, l86)?;
                    ops::i32_store8(vm, 0, l91, 4u32, l87)?;
                    ops::i32_store(vm, 0, l91, 8u32, l89)?;
                    ops::i32_store(vm, 0, l91, 12u32, l90)?;
                    l92 = l91;
                    return Ok(l92);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
            l93 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 0u32)?;
            l94 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
            l95 = s_i32_0;
            l96 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l96, l95) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l94, ops::i32_mul(l96, 4i32)), 0u32)?;
                    l97 = s_i32_0;
                    'blk_13: {
                        s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                        l98 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l98, host)?;
                        l99 = s_i32_0;
                        l100 = l7;
                        l101 = l99;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l100, l101, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                l102 = l7;
                                l103 = l99;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l102, l103, host)?;
                                l7 = s_i32_0;
                                l104 = l2;
                                l105 = l99;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l104, l105, host)?;
                            } else {
                            }
                        }
                    }
                    l96 = ops::i32_add(l96, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l106 = l11;
            l107 = l37;
            l108 = 1114723i64;
            l109 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l110 = s_i32_0;
            ops::i64_store(vm, 0, l110, 0u32, l108)?;
            ops::i64_store(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l106, l107, l111, host)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l112, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l113 = l11;
                    l114 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    l116 = l115;
                    s_i32_0 = ops::i32_load(vm, 0, l112, 12u32)?;
                    l117 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, l113)?;
                    ops::i32_store8(vm, 0, l118, 4u32, l114)?;
                    ops::i32_store(vm, 0, l118, 8u32, l116)?;
                    ops::i32_store(vm, 0, l118, 12u32, l117)?;
                    l119 = l118;
                    return Ok(l119);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l112, 8u32)?;
            l120 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
            l121 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
            l122 = s_i32_0;
            l123 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l123, l122) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l121, ops::i32_mul(l123, 4i32)), 0u32)?;
                    l124 = s_i32_0;
                    'blk_18: {
                        l125 = l11;
                        s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                        l126 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l125, l126, host)?;
                        l127 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_19: {
                            if s_i32_0 != 0 {
                                l128 = l11;
                                l129 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l130 = s_i32_0;
                                ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                l131 = l130;
                                s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                                l132 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l133 = s_i32_0;
                                ops::i32_store(vm, 0, l133, 0u32, l128)?;
                                ops::i32_store8(vm, 0, l133, 4u32, l129)?;
                                ops::i32_store(vm, 0, l133, 8u32, l131)?;
                                ops::i32_store(vm, 0, l133, 12u32, l132)?;
                                l134 = l133;
                                return Ok(l134);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l127, 5u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_20: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
                                l135 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l135, host)?;
                                l136 = s_i32_0;
                                l137 = l136;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l137, host)?;
                                'blk_21: {
                                    if s_i32_0 != 0 {
                                        l138 = l11;
                                        l139 = l136;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l138, l139, host)?;
                                        l140 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l140, 0u32)?;
                                        l11 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
                                        l141 = s_i32_0;
                                        l142 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l141, l142, host)?;
                                        'blk_22: {
                                            if s_i32_0 != 0 {
                                                l143 = l11;
                                                l144 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                l145 = s_i32_0;
                                                ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                                                ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                                                l146 = l145;
                                                s_i32_0 = ops::i32_load(vm, 0, l140, 8u32)?;
                                                l147 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                l148 = s_i32_0;
                                                ops::i32_store(vm, 0, l148, 0u32, l143)?;
                                                ops::i32_store8(vm, 0, l148, 4u32, l144)?;
                                                ops::i32_store(vm, 0, l148, 8u32, l146)?;
                                                ops::i32_store(vm, 0, l148, 12u32, l147)?;
                                                l149 = l148;
                                                return Ok(l149);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
                                        l150 = s_i32_0;
                                        l151 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l150, l151, host)?;
                                        'blk_23: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l140, 8u32)?;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 19usize, s_i32_0, host)?;
                                                l152 = s_i64_0;
                                                l153 = 1i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l152, l153, host)?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_24: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l140, 8u32)?;
                                                l154 = s_i32_0;
                                                l155 = 0i64;
                                                l156 = 1114112i64;
                                                l157 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                l158 = s_i32_0;
                                                ops::i64_store(vm, 0, l158, 0u32, l156)?;
                                                ops::i64_store(vm, 0, l158, 8u32, l157)?;
                                                l159 = l158;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l154, l155, l159, host)?;
                                                l160 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l160, host)?;
                                                l161 = s_i32_0;
                                                l162 = l7;
                                                l163 = l161;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l162, l163, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                'blk_25: {
                                                    if s_i32_0 != 0 {
                                                        l164 = l7;
                                                        l165 = l161;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l164, l165, host)?;
                                                        l7 = s_i32_0;
                                                        l166 = l2;
                                                        l167 = l161;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l166, l167, host)?;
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
                    l123 = ops::i32_add(l123, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            l168 = l11;
            l169 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l170 = s_i32_0;
            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
            ops::i32_store(vm, 0, l170, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l170, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l170, 16u32, l169)?;
            l171 = l170;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l168, l171, host)?;
            l172 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l172, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l172, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    l173 = l11;
                    l174 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l175 = s_i32_0;
                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                    l176 = l175;
                    s_i32_0 = ops::i32_load(vm, 0, l172, 12u32)?;
                    l177 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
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
            'blk_27: {
                'blk_28: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l183, l182) != 0 {
                        break 'blk_27;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l181, ops::i32_mul(l183, 4i32)), 0u32)?;
                    l184 = s_i32_0;
                    'blk_29: {
                        l185 = l11;
                        l186 = 1i32;
                        l187 = 1114722i64;
                        l188 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l189 = s_i32_0;
                        ops::i64_store(vm, 0, l189, 0u32, l187)?;
                        ops::i64_store(vm, 0, l189, 8u32, l188)?;
                        l190 = l189;
                        l191 = 0i32;
                        l192 = 1114112i64;
                        l193 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l194 = s_i32_0;
                        ops::i64_store(vm, 0, l194, 0u32, l192)?;
                        ops::i64_store(vm, 0, l194, 8u32, l193)?;
                        l195 = l194;
                        l196 = 1i32;
                        l197 = l184;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l197, host)?;
                        l198 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l185, l186, l190, l191, l195, l196, l198, host)?;
                        l199 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l199, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_30: {
                            if s_i32_0 != 0 {
                                l200 = l11;
                                l201 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l202 = s_i32_0;
                                ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                                ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                                l203 = l202;
                                s_i32_0 = ops::i32_load(vm, 0, l199, 12u32)?;
                                l204 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l205 = s_i32_0;
                                ops::i32_store(vm, 0, l205, 0u32, l200)?;
                                ops::i32_store8(vm, 0, l205, 4u32, l201)?;
                                ops::i32_store(vm, 0, l205, 8u32, l203)?;
                                ops::i32_store(vm, 0, l205, 12u32, l204)?;
                                l206 = l205;
                                return Ok(l206);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l199, 8u32)?;
                        l207 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l207, 0u32)?;
                        l208 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l207, 4u32)?;
                        l209 = s_i32_0;
                        l210 = 0i32;
                        'blk_31: {
                            'blk_32: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l210, l209) != 0 {
                                    break 'blk_31;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l208, ops::i32_mul(l210, 4i32)), 0u32)?;
                                l211 = s_i32_0;
                                'blk_33: {
                                    s_i32_0 = ops::i32_load(vm, 0, l211, 8u32)?;
                                    l212 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l212, host)?;
                                    l213 = s_i32_0;
                                    l214 = l213;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l214, host)?;
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l215 = l11;
                                            l216 = l213;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l215, l216, host)?;
                                            l217 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l217, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l217, 4u32)?;
                                            l218 = s_i32_0;
                                            l219 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l218, l219, host)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    l220 = l11;
                                                    l221 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l222 = s_i32_0;
                                                    ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
                                                    ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
                                                    l223 = l222;
                                                    s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
                                                    l224 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                    l225 = s_i32_0;
                                                    ops::i32_store(vm, 0, l225, 0u32, l220)?;
                                                    ops::i32_store8(vm, 0, l225, 4u32, l221)?;
                                                    ops::i32_store(vm, 0, l225, 8u32, l223)?;
                                                    ops::i32_store(vm, 0, l225, 12u32, l224)?;
                                                    l226 = l225;
                                                    return Ok(l226);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l217, 4u32)?;
                                            l227 = s_i32_0;
                                            l228 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l227, l228, host)?;
                                            'blk_36: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 19usize, s_i32_0, host)?;
                                                    l229 = s_i64_0;
                                                    l230 = 3i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 20usize, l229, l230, host)?;
                                                    'blk_37: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
                                                            l231 = s_i32_0;
                                                            l232 = 0i64;
                                                            l233 = 1114112i64;
                                                            l234 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l235 = s_i32_0;
                                                            ops::i64_store(vm, 0, l235, 0u32, l233)?;
                                                            ops::i64_store(vm, 0, l235, 8u32, l234)?;
                                                            l236 = l235;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l231, l232, l236, host)?;
                                                            l237 = s_i32_0;
                                                            l238 = 1114696i64;
                                                            l239 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l240 = s_i32_0;
                                                            ops::i64_store(vm, 0, l240, 0u32, l238)?;
                                                            ops::i64_store(vm, 0, l240, 8u32, l239)?;
                                                            l241 = l240;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l237, l241, host)?;
                                                            'blk_38: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
                                                                    l242 = s_i32_0;
                                                                    l243 = 2i64;
                                                                    l244 = 1114112i64;
                                                                    l245 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                                    l246 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l246, 0u32, l244)?;
                                                                    ops::i64_store(vm, 0, l246, 8u32, l245)?;
                                                                    l247 = l246;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l242, l243, l247, host)?;
                                                                    l248 = s_i32_0;
                                                                    l249 = 1114723i64;
                                                                    l250 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                                    l251 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l251, 0u32, l249)?;
                                                                    ops::i64_store(vm, 0, l251, 8u32, l250)?;
                                                                    l252 = l251;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l248, l252, host)?;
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
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    l253 = l11;
                                                    l254 = l213;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l253, l254, host)?;
                                                    l255 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l255, 0u32)?;
                                                    l11 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l255, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    'blk_40: {
                                                        if s_i32_0 != 0 {
                                                            l256 = l11;
                                                            l257 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l258 = s_i32_0;
                                                            ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
                                                            ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
                                                            l259 = l258;
                                                            s_i32_0 = ops::i32_load(vm, 0, l255, 8u32)?;
                                                            l260 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l261 = s_i32_0;
                                                            ops::i32_store(vm, 0, l261, 0u32, l256)?;
                                                            ops::i32_store8(vm, 0, l261, 4u32, l257)?;
                                                            ops::i32_store(vm, 0, l261, 8u32, l259)?;
                                                            ops::i32_store(vm, 0, l261, 12u32, l260)?;
                                                            l262 = l261;
                                                            return Ok(l262);
                                                        } else {
                                                        }
                                                    }
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l255, 5u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    'blk_41: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
                                                            l263 = s_i32_0;
                                                            l264 = 1i64;
                                                            l265 = 1114112i64;
                                                            l266 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l267 = s_i32_0;
                                                            ops::i64_store(vm, 0, l267, 0u32, l265)?;
                                                            ops::i64_store(vm, 0, l267, 8u32, l266)?;
                                                            l268 = l267;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 21usize, l263, l264, l268, host)?;
                                                            l269 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l269, host)?;
                                                            l270 = s_i32_0;
                                                            l271 = l7;
                                                            l272 = l270;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l271, l272, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                            'blk_42: {
                                                                if s_i32_0 != 0 {
                                                                    l273 = l7;
                                                                    l274 = l270;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l273, l274, host)?;
                                                                    l7 = s_i32_0;
                                                                    l275 = l2;
                                                                    l276 = l270;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l275, l276, host)?;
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
                                l210 = ops::i32_add(l210, 1i32);
                                continue 'blk_32;
                                break 'blk_32;
                            }
                        }
                    }
                    l183 = ops::i32_add(l183, 1i32);
                    continue 'blk_28;
                    break 'blk_28;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l277 = l11;
    l278 = 1i32;
    l279 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l280 = s_i32_0;
    ops::i32_store(vm, 0, l280, 0u32, ops::i32_add(l280, 16i32))?;
    ops::i32_store(vm, 0, l280, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l280, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l280, 12u32, 1i32)?;
    l281 = l280;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l282 = s_i32_0;
    ops::i32_store(vm, 0, l282, 0u32, l277)?;
    ops::i32_store8(vm, 0, l282, 4u32, l278)?;
    ops::i32_store(vm, 0, l282, 8u32, l279)?;
    ops::i32_store(vm, 0, l282, 12u32, l281)?;
    l283 = l282;
    return Ok(l283);
    }

    #[inline(never)]
    pub fn f_1428c3a6c1f1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    l4 = l0;
    l5 = 0i64;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l4, l5, l9, host)?;
    l10 = s_i32_0;
    l11 = 1116039i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l14, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    l16 = l0;
    let __t0 = l16;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
    }

    #[inline(never)]
    pub fn f_1428c3a6c1f1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1428c3a6c1f1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
