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

//! Generated native Rust WebAssembly substitute chunk `85899_83092`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_05019eae51f1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    vm.set_mapped_i32(g_map, 6usize, 5i32)?;
    vm.set_mapped_i32(g_map, 7usize, 6i32)?;
    vm.set_mapped_i32(g_map, 8usize, 7i32)?;
    l0 = 0i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 9usize, l2)?;
    l3 = 1i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 10usize, l5)?;
    l6 = -1i64;
    l7 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 11usize, l8)?;
    vm.set_mapped_i32(g_map, 12usize, -1i32)?;
    l9 = 0i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 13usize, l11)?;
    l12 = 1i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 14usize, l14)?;
    l15 = -1i64;
    l16 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 15usize, l17)?;
    l18 = 0i64;
    l19 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 16usize, l20)?;
    l21 = -1i64;
    l22 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 17usize, l23)?;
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
    vm.set_mapped_i32(g_map, 18usize, l27)?;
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
    vm.set_mapped_i32(g_map, 19usize, l32)?;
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
    vm.set_mapped_i32(g_map, 20usize, l37)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_e14aa60924b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_73d01ce6c723(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_d66c7c67cd77(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_1683fe470e89(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l4 = s_i64_0;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i64_store(vm, 0, l6, 8u32, l4)?;
            ops::i32_store8(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i64_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store8(vm, 0, l10, 16u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e9acc1e7e8a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 4294967295i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_b7844aa46a78(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 255i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 1u32, l6)?;
            ops::i32_store8(vm, 0, l8, 2u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store8(vm, 0, l12, 1u32, l10)?;
            ops::i32_store8(vm, 0, l12, 2u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_cf7fca72e536(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 9223372036854775807i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 3usize, s_i64_0, host)?;
            l6 = s_i64_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i64_store(vm, 0, l8, 8u32, l6)?;
            ops::i32_store8(vm, 0, l8, 16u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i64_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store8(vm, 0, l12, 16u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_0de72da6e707(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 2147483647i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_7f921a2e0bae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, l0, host)?;
            l4 = s_i64_0;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_7d5da43ea591(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l4 = s_i64_0;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_c3475e0185ef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_354f0c2ef596(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = ops::i32_eqz(s_i32_0);
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_cc1f4320ad2b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            l4 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l6 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_357e8a367fa4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_cb63f2722b6b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = l0;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_cb63f2722b6b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cb63f2722b6b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5298e04d048e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_3f3436189a48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l8 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, l9, host)?;
    l10 = s_i64_0;
    l11 = l7;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l10, l11, host)?;
    l12 = s_i64_0;
    l13 = l4;
    l14 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_d525914873d9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l8 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, l9, host)?;
    l10 = s_i64_0;
    l11 = l7;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l10, l11, host)?;
    l12 = s_i64_0;
    l13 = l4;
    l14 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_ea0e2f37f9be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 4294967295i64;
    l3 = l0;
    l4 = l2;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l0;
    l7 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i64_0;
    l9 = l1;
    l10 = l2;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l9, l10, host)?;
    l11 = s_i64_0;
    l12 = l1;
    l13 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l12, l13, host)?;
    l14 = s_i64_0;
    l15 = l5;
    l16 = l11;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l15, l16, host)?;
    l17 = s_i64_0;
    l18 = l5;
    l19 = l14;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l18, l19, host)?;
    l20 = s_i64_0;
    l21 = l8;
    l22 = l11;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l21, l22, host)?;
    l23 = s_i64_0;
    l24 = l8;
    l25 = l14;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l24, l25, host)?;
    l26 = s_i64_0;
    l27 = l17;
    l28 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l27, l28, host)?;
    l29 = s_i64_0;
    l30 = l20;
    l31 = l2;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l30, l31, host)?;
    l32 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l29, l32, host)?;
    l33 = s_i64_0;
    l34 = l23;
    l35 = l2;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l34, l35, host)?;
    l36 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l33, l36, host)?;
    l37 = s_i64_0;
    l38 = l17;
    l39 = l2;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l38, l39, host)?;
    l40 = s_i64_0;
    l41 = l37;
    l42 = l2;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l41, l42, host)?;
    l43 = s_i64_0;
    l44 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l43, l44, host)?;
    l45 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l40, l45, host)?;
    l46 = s_i64_0;
    l47 = l26;
    l48 = l20;
    l49 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l48, l49, host)?;
    l50 = s_i64_0;
    l51 = l23;
    l52 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l51, l52, host)?;
    l53 = s_i64_0;
    l54 = l37;
    l55 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l54, l55, host)?;
    l56 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l53, l56, host)?;
    l57 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l50, l57, host)?;
    l58 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l47, l58, host)?;
    l59 = s_i64_0;
    l60 = l46;
    l61 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    l63 = l62;
    return Ok(l63);
    }

    #[inline(never)]
    pub fn f_69dfafaa3e98(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, l6, host)?;
    l7 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l8 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, l9, host)?;
    l10 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, l10, host)?;
    l11 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 0u32)?;
    l12 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l13 = s_i64_0;
    l14 = l11;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l13, l14, host)?;
    l15 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l12)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_cd530265b1d6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    l5 = l0;
    let __t0 = l4;
    let __t1 = l5;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_cd530265b1d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cd530265b1d6_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7fda3c5d9aa4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_7fda3c5d9aa4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7fda3c5d9aa4_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_12e6e450bd4f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = s_i64_0;
    l4 = l2;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l3;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            return Ok(l8);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l9 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l10 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
    l11 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l12 = s_i64_0;
    l13 = l3;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l12, l13, host)?;
    l14 = s_i32_0;
    l15 = l2;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l15, l16, host)?;
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
    l18 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
    l19 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l18, l19, host)?;
    l20 = s_i64_0;
    l21 = l20;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l23 = 0i32;
            return Ok(l23);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l14, 0u32)?;
    l24 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 0u32)?;
    l25 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l24, l25, host)?;
    l26 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
    l27 = s_i64_0;
    l28 = l26;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l27, l28, host)?;
    l29 = s_i64_0;
    l30 = l29;
    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
    l31 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l30, l31, host)?;
    l32 = s_i32_0;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_537c9be479f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l3 = l1;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    l5 = ops::i32_eqz(s_i32_0);
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_4e7c496cb694(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l4;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            l11 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l12 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_b56b3c67ebf9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            l5 = l0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l11 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_e1a8ac9575db(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, l6, host)?;
    l7 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l4)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_077ec8f1f8cf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_c51edd93354f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    l4 = l1;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
        } else {
            l6 = l1;
            l7 = 64i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l8 = l2;
                    l9 = l1;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l8, l9, host)?;
                    l10 = s_i64_0;
                    l11 = l3;
                    l12 = l1;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l11, l12, host)?;
                    l13 = s_i64_0;
                    l14 = l2;
                    l15 = 64i32;
                    l16 = l1;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
                    l17 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l14, l17, host)?;
                    l18 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l13, l18, host)?;
                    l19 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l10)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = l20;
                } else {
                    l21 = l1;
                    l22 = 64i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l23 = 0i64;
                            l24 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = l25;
                        } else {
                            l26 = 0i64;
                            l27 = l2;
                            l28 = l1;
                            l29 = 64i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l28, l29, host)?;
                            l30 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l27, l30, host)?;
                            l31 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i64_store(vm, 0, l32, 0u32, l26)?;
                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                            s_i32_0 = l32;
                        }
                    }
                }
            }
        }
    }
    l33 = s_i32_0;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_9663f9a026bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    l4 = l1;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
        } else {
            l6 = l1;
            l7 = 64i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l8 = l2;
                    l9 = l1;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l8, l9, host)?;
                    l10 = s_i64_0;
                    l11 = l3;
                    l12 = 64i32;
                    l13 = l1;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
                    l14 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l11, l14, host)?;
                    l15 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l10, l15, host)?;
                    l16 = s_i64_0;
                    l17 = l3;
                    l18 = l1;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l17, l18, host)?;
                    l19 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l16)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = l20;
                } else {
                    l21 = l1;
                    l22 = 64i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l23 = l3;
                            l24 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = l25;
                        } else {
                            l26 = l3;
                            l27 = l1;
                            l28 = 64i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l28, host)?;
                            l29 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l26, l29, host)?;
                            l30 = s_i64_0;
                            l31 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i64_store(vm, 0, l32, 0u32, l30)?;
                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                            s_i32_0 = l32;
                        }
                    }
                }
            }
        }
    }
    l33 = s_i32_0;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_0da42f8f8995(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = l1;
    l3 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 1i32;
            l9 = l0;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
            l11 = s_i32_0;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_43841176cf48_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 127i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
        } else {
            l7 = l0;
            l8 = l4;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            l9 = s_i32_0;
            l10 = l0;
            l11 = 128i32;
            l12 = l4;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l13, host)?;
            l14 = s_i32_0;
            let __t0 = l9;
            let __t1 = l14;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 6usize, __t0, __t1);
        }
    }
    l15 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
    }

    #[inline(never)]
    pub fn f_43841176cf48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_43841176cf48_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6f42153fd4a7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
        } else {
            l4 = 64i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_648567787d83(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
        } else {
            l4 = 64i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_8342713476ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_875f59036c9b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 64i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l4 = s_i64_0;
            l5 = l1;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l4, l5, host)?;
            l6 = s_i64_0;
            l7 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, l7, host)?;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            l8 = s_i64_0;
            l9 = l1;
            l10 = 64i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
            l11 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l8, l11, host)?;
            l12 = s_i64_0;
            l13 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l12, l13, host)?;
        }
    }
    l14 = s_i64_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_9782f055a527(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 64i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l4 = s_i64_0;
            l5 = 1i64;
            l6 = l1;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l5, l6, host)?;
            l7 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, l7, host)?;
            l8 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l11 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            l12 = s_i64_0;
            l13 = 1i64;
            l14 = l1;
            l15 = 64i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
            l16 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l13, l16, host)?;
            l17 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l12, l17, host)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l11)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = l19;
        }
    }
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_73941fddd647(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l6)?;
            ops::i32_store8(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = l0;
    l11 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l13 = s_i32_0;
            l14 = l0;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l12)?;
            ops::i32_store(vm, 0, l16, 4u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store8(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l18 = s_i64_0;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l18, l19, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
            l20 = s_i64_0;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l22 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l23 = s_i64_0;
            l24 = 1i32;
            l25 = l22;
            l26 = l23;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l25, l26, host)?;
            l27 = s_i64_0;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            l31 = l22;
            l32 = l23;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l31, l32, host)?;
            l33 = s_i64_0;
            l34 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l24)?;
            ops::i32_store(vm, 0, l38, 4u32, l30)?;
            ops::i32_store(vm, 0, l38, 8u32, l36)?;
            ops::i32_store8(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l40 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l41 = s_i32_0;
    l42 = 127i32;
    l43 = i64::MIN;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l44 = l42;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l44, l45, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l42, host)?;
            l46 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
            l47 = s_i64_0;
            l48 = l43;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l47, l48, host)?;
            l49 = s_i64_0;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l49, l50, host)?;
            l51 = s_i32_0;
            l52 = l0;
            l53 = l46;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l52, l53, host)?;
            l54 = s_i64_0;
            l55 = l41;
            l56 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l55, l56, host)?;
            l57 = s_i32_0;
            l58 = l54;
            l59 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l57, l61, host)?;
            l41 = s_i32_0;
            'blk_7: {
                if l51 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l62 = l41;
                    l63 = l1;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l62, l63, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l64 = l41;
                    l65 = l1;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l64, l65, host)?;
                    l41 = s_i32_0;
                    l66 = l40;
                    l67 = l46;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l66, l67, host)?;
                    l40 = s_i32_0;
                } else {
                }
            }
            l68 = l42;
            l69 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l68, l69, host)?;
            l42 = s_i32_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l70 = 1i32;
    l71 = l40;
    l72 = l41;
    l73 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i32_store8(vm, 0, l74, 0u32, l70)?;
    ops::i32_store(vm, 0, l74, 4u32, l71)?;
    ops::i32_store(vm, 0, l74, 8u32, l72)?;
    ops::i32_store8(vm, 0, l74, 12u32, l73)?;
    l75 = l74;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_6be2424636c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l8 = s_i32_0;
    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
    ops::i32_store(vm, 0, l8, 4u32, l6)?;
    ops::i32_store8(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_4cc94ea0b07a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l8 = s_i32_0;
    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
    ops::i32_store(vm, 0, l8, 4u32, l6)?;
    ops::i32_store8(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_68bd8cc4da21(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_60feafa87b1f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    let __t0 = l1;
    let __t1 = l2;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_60feafa87b1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_60feafa87b1f_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4a23e0a4e879(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 55296i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
                    l5 = s_i64_0;
                    l6 = 57343i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_f3b2432207b6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 1114112i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, l2, host)?;
    l3 = s_i64_0;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_628a91205acb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 2228224i64;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, l2, host)?;
    l3 = s_i64_0;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_1549aea9d368_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = 517i32;
        } else {
            s_i32_0 = 518i32;
        }
    }
    l1 = s_i32_0;
    let __t0 = l1;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_1549aea9d368(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1549aea9d368_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_65d9fe9a59f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 1114112i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
                    l5 = s_i64_0;
                    l6 = 2228223i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_6b4a44e24877(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l2 = s_i64_0;
            l3 = 1114112i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_69644f3d49cb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l3 = s_i64_0;
            l4 = 2228224i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
                    l5 = s_i64_0;
                    l6 = 3342335i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_6ba7aca443fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l2 = s_i64_0;
            l3 = 2228224i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_ed8a101e587e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    l3 = l2;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l1;
            l6 = 127i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_0 = 1i64;
                } else {
                    l7 = l1;
                    l8 = 2047i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 2i64;
                        } else {
                            l9 = l1;
                            l10 = 65535i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 3i64;
                                } else {
                                    l11 = l1;
                                    l12 = 2097151i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 4i64;
                                        } else {
                                            l13 = l1;
                                            l14 = 67108863i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 5i64;
                                                } else {
                                                    l15 = l1;
                                                    l16 = 2147483647i64;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l15, l16, host)?;
                                                    'blk_7: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 6i64;
                                                        } else {
                                                            l17 = l1;
                                                            l18 = 68719476735i64;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l17, l18, host)?;
                                                            'blk_8: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = 7i64;
                                                                } else {
                                                                    l19 = l0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l19, host)?;
                                                                    l20 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l20, host)?;
                                                                    l21 = s_i32_0;
                                                                    l22 = 128i32;
                                                                    l23 = l21;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, l23, host)?;
                                                                    l24 = s_i32_0;
                                                                    l25 = l24;
                                                                    l26 = 38i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l26, host)?;
                                                                    l27 = s_i32_0;
                                                                    l28 = l27;
                                                                    l29 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l29, host)?;
                                                                    'blk_9: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 0i32;
                                                                        } else {
                                                                            l30 = l27;
                                                                            l31 = 5i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l30, l31, host)?;
                                                                            l32 = s_i32_0;
                                                                            l33 = 6i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l32, l33, host)?;
                                                                        }
                                                                    }
                                                                    l34 = s_i32_0;
                                                                    l35 = 8i64;
                                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l34, host)?;
                                                                    l36 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l35, l36, host)?;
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
        } else {
            l37 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l38, host)?;
            l39 = s_i32_0;
            l40 = 128i32;
            l41 = l39;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l40, l41, host)?;
            l42 = s_i32_0;
            l43 = l42;
            l44 = 38i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l43, l44, host)?;
            l45 = s_i32_0;
            l46 = l45;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l46, l47, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                } else {
                    l48 = l45;
                    l49 = 5i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l48, l49, host)?;
                    l50 = s_i32_0;
                    l51 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l50, l51, host)?;
                }
            }
            l52 = s_i32_0;
            l53 = 8i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l52, host)?;
            l54 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l53, l54, host)?;
        }
    }
    l55 = s_i64_0;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_1b63fa5af168(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = s_i64_0;
    l4 = l3;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l2;
            l7 = 127i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l2, host)?;
            l9 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l8, l9, host)?;
            return Ok(());
        } else {
        }
    }
    l10 = l3;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = l2;
            l13 = 68719476735i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l12, l13, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            l15 = 192i32;
            l16 = l2;
            l17 = 2047i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l16, l17, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                } else {
                    l18 = l2;
                    l19 = 65535i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l14 = 2i32;
                            l15 = 224i32;
                        } else {
                            l20 = l2;
                            l21 = 2097151i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l20, l21, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l14 = 3i32;
                                    l15 = 240i32;
                                } else {
                                    l22 = l2;
                                    l23 = 67108863i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l22, l23, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            l14 = 4i32;
                                            l15 = 248i32;
                                        } else {
                                            l24 = l2;
                                            l25 = 2147483647i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l24, l25, host)?;
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    l14 = 5i32;
                                                    l15 = 252i32;
                                                } else {
                                                    l14 = 6i32;
                                                    l15 = 254i32;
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
            l26 = l14;
            l27 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l26, l27, host)?;
            l28 = s_i32_0;
            l29 = l0;
            l30 = l15;
            l31 = l2;
            l32 = l28;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l31, l32, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l30, l33, host)?;
            l34 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l29, l34, host)?;
            l35 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    l36 = l35;
                    l37 = l14;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l36, l37, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_10;
                    }
                    l38 = l14;
                    l39 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l38, l39, host)?;
                    l40 = s_i32_0;
                    l41 = l35;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l40, l41, host)?;
                    l42 = s_i32_0;
                    l43 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l42, l43, host)?;
                    l44 = s_i32_0;
                    l45 = l0;
                    l46 = 128i32;
                    l47 = l2;
                    l48 = l44;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l47, l48, host)?;
                    l49 = s_i64_0;
                    l50 = 63i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l49, l50, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l46, l51, host)?;
                    l52 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l45, l52, host)?;
                    l53 = l35;
                    l54 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l53, l54, host)?;
                    l35 = s_i32_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            return Ok(());
        } else {
        }
    }
    l55 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l55, host)?;
    l56 = s_i32_0;
    l57 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l57, host)?;
    l58 = s_i32_0;
    l59 = 128i32;
    l60 = l58;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l59, l60, host)?;
    l61 = s_i32_0;
    l62 = l61;
    l63 = 38i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
    l64 = s_i32_0;
    l65 = l64;
    l66 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l65, l66, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
        } else {
            l67 = l64;
            l68 = 5i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l67, l68, host)?;
            l69 = s_i32_0;
            l70 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l69, l70, host)?;
        }
    }
    l71 = s_i32_0;
    l72 = l71;
    l73 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l72, l73, host)?;
    l74 = s_i32_0;
    l75 = l74;
    l76 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l75, l76, host)?;
    l77 = s_i32_0;
    l78 = l77;
    l79 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l78, l79, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l80 = l56;
            l81 = l77;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l80, l81, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            l82 = s_i64_0;
            l83 = 3i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l82, l83, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l84 = s_i32_0;
    l85 = l0;
    l86 = 255i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l85, l86, host)?;
    l87 = l0;
    l88 = 128i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l71, host)?;
    l89 = s_i32_0;
    l90 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l89, l90, host)?;
    l91 = s_i32_0;
    l92 = l84;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l91, l92, host)?;
    l93 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l88, l93, host)?;
    l94 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l87, l94, host)?;
    l95 = 0i32;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            l96 = l95;
            l97 = l74;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l96, l97, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_14;
            }
            l98 = l74;
            l99 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l98, l99, host)?;
            l100 = s_i32_0;
            l101 = l95;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l100, l101, host)?;
            l102 = s_i32_0;
            l103 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l102, l103, host)?;
            l104 = s_i32_0;
            l105 = l56;
            l106 = l104;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l105, l106, host)?;
            l107 = s_i32_0;
            l108 = l0;
            l109 = 128i32;
            s_i64_0 = ops::i64_load(vm, 0, l107, 0u32)?;
            l110 = s_i64_0;
            l111 = 63i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l110, l111, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l112 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l109, l112, host)?;
            l113 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l108, l113, host)?;
            l114 = l95;
            l115 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l114, l115, host)?;
            l95 = s_i32_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_0beae9795c32(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_ccbf178e4e30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i64;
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
                l7 = l1;
                l8 = l6;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l8, host)?;
                l9 = s_i64_0;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, l9, host)?;
                l1 = s_i64_0;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l1, host)?;
    l10 = s_i32_0;
    l11 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_6: {
                l16 = l10;
                l17 = l15;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l16, l17, host)?;
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_a78a7a894ab1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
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
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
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
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l5)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    l13 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l17 = 1i32;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l14, host)?;
            l18 = s_i64_0;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l18, l19, host)?;
            l20 = s_i32_0;
            l21 = l1;
            l22 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l21, l22, host)?;
            l23 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l17)?;
            ops::i32_store(vm, 0, l24, 4u32, l20)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    l26 = l14;
    l27 = 194i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l26, l27, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = 0i32;
            l29 = 0i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l29, l30, host)?;
            l31 = s_i32_0;
            l32 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l28)?;
            ops::i32_store(vm, 0, l33, 4u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    l35 = l14;
    l36 = 255i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l35, l36, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l37 = l1;
            l38 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l37, l38, host)?;
            l39 = s_i64_0;
            l40 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l39, l40, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l41 = 0i32;
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l42, l43, host)?;
                    l44 = s_i32_0;
                    l45 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l41)?;
                    ops::i32_store(vm, 0, l46, 4u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    return Ok(l47);
                } else {
                }
            }
            l48 = l0;
            l49 = l1;
            l50 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l49, l50, host)?;
            l51 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l48, l51, host)?;
            l52 = s_i32_0;
            l53 = l52;
            l54 = 192i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l53, l54, host)?;
            l55 = s_i32_0;
            l56 = 128i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l55, l56, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l57 = 0i32;
                    l58 = 0i64;
                    l59 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l58, l59, host)?;
                    l60 = s_i32_0;
                    l61 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l57)?;
                    ops::i32_store(vm, 0, l62, 4u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    return Ok(l63);
                } else {
                }
            }
            l64 = l52;
            l65 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l64, l65, host)?;
            l66 = s_i32_0;
            l67 = 15i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l66, l67, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l68 = s_i32_0;
            l69 = 8i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l68, host)?;
            l70 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l69, l70, host)?;
            vm.deduct_1(host)?;
            l71 = s_i64_0;
            l72 = l1;
            l73 = l71;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l72, l73, host)?;
            l74 = s_i64_0;
            l75 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l74, l75, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l76 = 0i32;
                    l77 = 0i64;
                    l78 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l77, l78, host)?;
                    l79 = s_i32_0;
                    l80 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l76)?;
                    ops::i32_store(vm, 0, l81, 4u32, l79)?;
                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                    l82 = l81;
                    return Ok(l82);
                } else {
                }
            }
            l84 = l52;
            l85 = 3i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l84, l85, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
            l86 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, l86, host)?;
            l83 = s_i32_0;
            l87 = 2i64;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    l88 = l87;
                    l89 = l71;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l88, l89, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_8;
                    }
                    l90 = l0;
                    l91 = l1;
                    l92 = l87;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l91, l92, host)?;
                    l93 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l90, l93, host)?;
                    l94 = s_i32_0;
                    l95 = l94;
                    l96 = 192i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l95, l96, host)?;
                    l97 = s_i32_0;
                    l98 = 128i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l97, l98, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l99 = 0i32;
                            l100 = 0i64;
                            l101 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l100, l101, host)?;
                            l102 = s_i32_0;
                            l103 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store8(vm, 0, l104, 0u32, l99)?;
                            ops::i32_store(vm, 0, l104, 4u32, l102)?;
                            ops::i64_store(vm, 0, l104, 8u32, l103)?;
                            l105 = l104;
                            return Ok(l105);
                        } else {
                        }
                    }
                    l106 = l83;
                    l107 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l106, l107, host)?;
                    l108 = s_i32_0;
                    l109 = l94;
                    l110 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l109, l110, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l111 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, l111, host)?;
                    l112 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l108, l112, host)?;
                    l83 = s_i32_0;
                    l113 = l87;
                    l114 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l113, l114, host)?;
                    l87 = s_i64_0;
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            l115 = l68;
            l116 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l115, l116, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 36i32;
                } else {
                    l117 = 32i32;
                    l118 = 6i32;
                    l119 = l68;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l118, l119, host)?;
                    l120 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l117, l120, host)?;
                }
            }
            l121 = s_i32_0;
            l122 = 1i64;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, l122, host)?;
            l123 = s_i32_0;
            l124 = l121;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l123, l124, host)?;
            l125 = s_i32_0;
            l126 = l83;
            l127 = l125;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l126, l127, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l128 = 0i32;
                    l129 = 0i64;
                    l130 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l129, l130, host)?;
                    l131 = s_i32_0;
                    l132 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store8(vm, 0, l133, 0u32, l128)?;
                    ops::i32_store(vm, 0, l133, 4u32, l131)?;
                    ops::i64_store(vm, 0, l133, 8u32, l132)?;
                    l134 = l133;
                    return Ok(l134);
                } else {
                }
            }
            l135 = 1i32;
            l136 = l83;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l136, host)?;
            l137 = s_i32_0;
            l138 = l1;
            l139 = l71;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l138, l139, host)?;
            l140 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l141 = s_i32_0;
            ops::i32_store8(vm, 0, l141, 0u32, l135)?;
            ops::i32_store(vm, 0, l141, 4u32, l137)?;
            ops::i64_store(vm, 0, l141, 8u32, l140)?;
            l142 = l141;
            return Ok(l142);
        } else {
        }
    }
    l143 = 7i64;
    l144 = 2147483648i64;
    l145 = 0i32;
    l146 = l14;
    l147 = 224i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l146, l147, host)?;
    l148 = s_i32_0;
    l149 = 192i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l148, l149, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l143 = 2i64;
            l144 = 128i64;
            l145 = 31i32;
        } else {
            l150 = l14;
            l151 = 240i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l150, l151, host)?;
            l152 = s_i32_0;
            l153 = 224i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l152, l153, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l143 = 3i64;
                    l144 = 2048i64;
                    l145 = 15i32;
                } else {
                    l154 = l14;
                    l155 = 248i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l154, l155, host)?;
                    l156 = s_i32_0;
                    l157 = 240i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l156, l157, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l143 = 4i64;
                            l144 = 65536i64;
                            l145 = 7i32;
                        } else {
                            l158 = l14;
                            l159 = 252i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l158, l159, host)?;
                            l160 = s_i32_0;
                            l161 = 248i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l160, l161, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l143 = 5i64;
                                    l144 = 2097152i64;
                                    l145 = 3i32;
                                } else {
                                    l162 = l14;
                                    l163 = 254i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l162, l163, host)?;
                                    l164 = s_i32_0;
                                    l165 = 252i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l164, l165, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l143 = 6i64;
                                            l144 = 67108864i64;
                                            l145 = 1i32;
                                        } else {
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
    l166 = l1;
    l167 = l143;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l166, l167, host)?;
    l168 = s_i64_0;
    l169 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l168, l169, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l170 = 0i32;
            vm.deduct_1(host)?;
            l171 = 0i64;
            l172 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l171, l172, host)?;
            l173 = s_i32_0;
            l174 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l175 = s_i32_0;
            ops::i32_store8(vm, 0, l175, 0u32, l170)?;
            ops::i32_store(vm, 0, l175, 4u32, l173)?;
            ops::i64_store(vm, 0, l175, 8u32, l174)?;
            l176 = l175;
            return Ok(l176);
        } else {
        }
    }
    l178 = l14;
    vm.deduct_1(host)?;
    l179 = l145;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l178, l179, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
    l177 = s_i64_0;
    l180 = 1i64;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            l181 = l180;
            l182 = l143;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l181, l182, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_19;
            }
            l183 = l0;
            l184 = l1;
            l185 = l180;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l184, l185, host)?;
            l186 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l183, l186, host)?;
            l187 = s_i32_0;
            l188 = l187;
            l189 = 192i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l188, l189, host)?;
            l190 = s_i32_0;
            l191 = 128i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l190, l191, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    l192 = 0i32;
                    l193 = 0i64;
                    l194 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l193, l194, host)?;
                    l195 = s_i32_0;
                    l196 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l197 = s_i32_0;
                    ops::i32_store8(vm, 0, l197, 0u32, l192)?;
                    ops::i32_store(vm, 0, l197, 4u32, l195)?;
                    ops::i64_store(vm, 0, l197, 8u32, l196)?;
                    l198 = l197;
                    return Ok(l198);
                } else {
                }
            }
            l199 = l177;
            l200 = 6i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 25usize, l199, l200, host)?;
            l201 = s_i64_0;
            l202 = l187;
            l203 = 63i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l202, l203, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
            l204 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 26usize, l201, l204, host)?;
            l177 = s_i64_0;
            l205 = l180;
            l206 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l205, l206, host)?;
            l180 = s_i64_0;
            continue 'blk_20;
            break 'blk_20;
        }
    }
    l207 = l177;
    l208 = l144;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l207, l208, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            l209 = 0i32;
            l210 = 0i64;
            l211 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l210, l211, host)?;
            l212 = s_i32_0;
            l213 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l214 = s_i32_0;
            ops::i32_store8(vm, 0, l214, 0u32, l209)?;
            ops::i32_store(vm, 0, l214, 4u32, l212)?;
            ops::i64_store(vm, 0, l214, 8u32, l213)?;
            l215 = l214;
            return Ok(l215);
        } else {
        }
    }
    l216 = 1i32;
    l217 = l177;
    l218 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l217, l218, host)?;
    l219 = s_i32_0;
    l220 = l1;
    l221 = l143;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l220, l221, host)?;
    l222 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l223 = s_i32_0;
    ops::i32_store8(vm, 0, l223, 0u32, l216)?;
    ops::i32_store(vm, 0, l223, 4u32, l219)?;
    ops::i64_store(vm, 0, l223, 8u32, l222)?;
    l224 = l223;
    return Ok(l224);
    }

    #[inline(never)]
    pub fn f_d511783b9e7e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 2i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l6 = l5;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l8 = l0;
            l9 = l5;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            l16 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l17 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, l17, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l18 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    l20 = s_i32_0;
    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
    ops::i32_store(vm, 0, l20, 4u32, l19)?;
    l21 = l20;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_04249f4a045a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l3 = l2;
    l4 = 203i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = l2;
            l6 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l7 = l2;
                    l8 = 616i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = 255i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 20u32, l11)?;
            s_i32_0 = l12;
        } else {
            l13 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 16u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_2f89acb9f057_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            l2 = l1;
            let __t0 = l2;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
        } else {
            l3 = 316i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_2f89acb9f057(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2f89acb9f057_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_eebab286deb8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = 270i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l7, host)?;
    l8 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l9 = l8;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l9, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l11 = l0;
            l12 = l8;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l11, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l13, host)?;
            l14 = s_i32_0;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l15, host)?;
            l16 = s_i32_0;
            l17 = l16;
            l18 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l17, l18, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l19 = l16;
                    l20 = 271i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l19, l20, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l21 = l8;
                            l22 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l21, l22, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    l23 = l14;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l23, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l24 = l16;
                                            l25 = 262i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, l25, host)?;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l26 = l4;
                    l27 = 255i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                    l28 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l26, l28, host)?;
                } else {
                }
            }
            l29 = l4;
            l30 = l14;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l29, l30, host)?;
            l31 = l8;
            l32 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l31, l32, host)?;
            l8 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l33 = l4;
    l34 = 271i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l34, host)?;
    l35 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l33, l35, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l4, host)?;
    l36 = s_i32_0;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_aed1277777ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = 5i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = 260i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l7, host)?;
    l8 = l4;
    l9 = 262i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l10 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l10, host)?;
    l11 = l4;
    l12 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l12, host)?;
    l13 = l4;
    l14 = 263i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
    l15 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l13, l15, host)?;
    l16 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_3: {
                l21 = l20;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l21, host)?;
                l22 = s_i32_0;
                l23 = l22;
                l24 = 261i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l23, l24, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l25 = l22;
                        l26 = 255i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l27 = l4;
                        l28 = 255i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l28, host)?;
                        l29 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l29, host)?;
                    } else {
                    }
                }
                l30 = l4;
                l31 = l20;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l30, l31, host)?;
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l32 = l4;
    l33 = 261i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l33, host)?;
    l34 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l32, l34, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    l35 = s_i32_0;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_2575dab4464c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l29: i64 = 0i64;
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
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l2;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 127i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
            l10 = s_i32_0;
            l11 = 7i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 16u32, l6)?;
            ops::i32_store(vm, 0, l13, 20u32, l8)?;
            ops::i32_store(vm, 0, l13, 24u32, l10)?;
            ops::i32_store(vm, 0, l13, 28u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 26i64, host)?;
    l15 = s_i32_0;
    l16 = l15;
    l17 = 6i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l17, host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l16, l18, host)?;
    l19 = l15;
    l20 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l20, host)?;
    l21 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, l21, host)?;
    'blk_2: {
        if l1 != 0 {
            l22 = l15;
            l23 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l23, host)?;
            l24 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l22, l24, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 22i64, host)?;
    l25 = s_i32_0;
    l26 = l2;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l27 = l26;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l27, l28, host)?;
            if ops::i32_eqz(ops::i32_eqz(s_i32_0)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            l29 = s_i64_0;
            l30 = 63i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l29, l30, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
            l31 = s_i32_0;
            l32 = l25;
            l33 = 127i32;
            l34 = l31;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l33, l34, host)?;
            l35 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l32, l35, host)?;
            l36 = l26;
            l37 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l36, l37, host)?;
            l26 = s_i32_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l25, host)?;
    l38 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l39 = l38;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l39, l40, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l41 = l38;
            l42 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l41, l42, host)?;
            l38 = s_i64_0;
            l43 = l15;
            l44 = l25;
            l45 = l38;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l44, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l46, host)?;
            l47 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l43, l47, host)?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l48 = l15;
    l49 = 7i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l49, host)?;
    l50 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l48, l50, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l15, host)?;
    l51 = s_i32_0;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_cf5d3201a471_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 199i32;
    l2 = 0i32;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    let __t0 = l1;
    let __t1 = l2;
    let __t2 = l4;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_cf5d3201a471(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cf5d3201a471_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b5ca096f3c9a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 0i32;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l4, host)?;
    l5 = s_i32_0;
    let __t0 = l2;
    let __t1 = l3;
    let __t2 = l5;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_b5ca096f3c9a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b5ca096f3c9a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cb00f38725f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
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
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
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
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 10i64;
    l3 = l1;
    l4 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = 3i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l5, l6, host)?;
    l7 = s_i64_0;
    l8 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l9, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l10 = s_i32_0;
    l11 = l10;
    l12 = 203i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
    l13 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, l13, host)?;
    l14 = l10;
    l15 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l15, host)?;
    l16 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, l16, host)?;
    l17 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l18 = l17;
            l19 = 3i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l18, l19, host)?;
            l20 = s_i64_0;
            l21 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l20, l21, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l22 = l0;
            l23 = l17;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l22, l23, host)?;
            l24 = s_i32_0;
            l25 = l0;
            l26 = l17;
            l27 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l26, l27, host)?;
            l28 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l25, l28, host)?;
            l29 = s_i32_0;
            l30 = l0;
            l31 = l17;
            l32 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l31, l32, host)?;
            l33 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l30, l33, host)?;
            l34 = s_i32_0;
            l35 = l10;
            l36 = 127i32;
            l37 = l24;
            l38 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l37, l38, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l36, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l40, host)?;
            l41 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l35, l41, host)?;
            l42 = l10;
            l43 = 127i32;
            l44 = l24;
            l45 = 3i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l44, l45, host)?;
            l46 = s_i32_0;
            l47 = 4i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l46, l47, host)?;
            l48 = s_i32_0;
            l49 = l29;
            l50 = 4i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l49, l50, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l48, l51, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l43, l52, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l53, host)?;
            l54 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l42, l54, host)?;
            l55 = l10;
            l56 = 127i32;
            l57 = l29;
            l58 = 15i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l57, l58, host)?;
            l59 = s_i32_0;
            l60 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l59, l60, host)?;
            l61 = s_i32_0;
            l62 = l34;
            l63 = 6i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l62, l63, host)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l61, l64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l56, l65, host)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l66, host)?;
            l67 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l55, l67, host)?;
            l68 = l10;
            l69 = 127i32;
            l70 = l34;
            l71 = 63i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l70, l71, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l72 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l69, l72, host)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l73, host)?;
            l74 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l68, l74, host)?;
            l75 = l17;
            l76 = 3i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l75, l76, host)?;
            l17 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l77 = l1;
    l78 = l17;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 18usize, l77, l78, host)?;
    l79 = s_i64_0;
    l80 = l79;
    l81 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l80, l81, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l82 = l0;
            l83 = l17;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l82, l83, host)?;
            l84 = s_i32_0;
            l85 = l10;
            l86 = 127i32;
            l87 = l84;
            l88 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l87, l88, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l86, l89, host)?;
            l90 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l90, host)?;
            l91 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l85, l91, host)?;
            l92 = l10;
            l93 = 127i32;
            l94 = l84;
            l95 = 3i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l94, l95, host)?;
            l96 = s_i32_0;
            l97 = 4i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l96, l97, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            l98 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l93, l98, host)?;
            l99 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l99, host)?;
            l100 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l92, l100, host)?;
            l101 = l10;
            l102 = 195i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l102, host)?;
            l103 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l101, l103, host)?;
            l104 = l10;
            l105 = 195i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l105, host)?;
            l106 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l104, l106, host)?;
        } else {
            l107 = l79;
            l108 = 2i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l107, l108, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l109 = l0;
                    l110 = l17;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l109, l110, host)?;
                    l111 = s_i32_0;
                    l112 = l0;
                    l113 = l17;
                    l114 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l113, l114, host)?;
                    l115 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l112, l115, host)?;
                    l116 = s_i32_0;
                    l117 = l10;
                    l118 = 127i32;
                    l119 = l111;
                    l120 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l119, l120, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l118, l121, host)?;
                    l122 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l122, host)?;
                    l123 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l117, l123, host)?;
                    l124 = l10;
                    l125 = 127i32;
                    l126 = l111;
                    l127 = 3i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l126, l127, host)?;
                    l128 = s_i32_0;
                    l129 = 4i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l128, l129, host)?;
                    l130 = s_i32_0;
                    l131 = l116;
                    l132 = 4i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l131, l132, host)?;
                    l133 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l130, l133, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                    l134 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l125, l134, host)?;
                    l135 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l135, host)?;
                    l136 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l124, l136, host)?;
                    l137 = l10;
                    l138 = 127i32;
                    l139 = l116;
                    l140 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l139, l140, host)?;
                    l141 = s_i32_0;
                    l142 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l141, l142, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                    l143 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l138, l143, host)?;
                    l144 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l144, host)?;
                    l145 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l137, l145, host)?;
                    l146 = l10;
                    l147 = 195i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l147, host)?;
                    l148 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l146, l148, host)?;
                } else {
                }
            }
        }
    }
    l149 = l10;
    l150 = 204i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l150, host)?;
    l151 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l149, l151, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l10, host)?;
    l152 = s_i32_0;
    return Ok(l152);
    }

    #[inline(never)]
    pub fn f_320175889d27(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 246i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = l2;
            l6 = 247i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l7 = l2;
                    l8 = 249i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l9 = l2;
                            l10 = 250i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
                        }
                    }
                }
            }
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_5d068ec32d21(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
            l5 = l1;
            return Ok(l5);
        } else {
        }
    }
    l6 = l0;
    l7 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
    l9 = s_i32_0;
    l10 = l9;
    l11 = 246i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l12 = l9;
            l13 = 247i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            s_i32_0 = 251i32;
        }
    }
    l14 = s_i32_0;
    l16 = l1;
    l17 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, l17, host)?;
    l15 = s_i64_0;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            l18 = l15;
            l19 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            l20 = l0;
            l21 = l15;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l20, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
            l23 = s_i32_0;
            l24 = l23;
            l25 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l25, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l26 = l15;
                    l27 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l26, l27, host)?;
                    l15 = s_i64_0;
                } else {
                    l28 = l23;
                    l29 = l14;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l28, l29, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l30 = l15;
                            l31 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l30, l31, host)?;
                            l32 = s_i64_0;
                            return Ok(l32);
                        } else {
                            l33 = l15;
                            l34 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l33, l34, host)?;
                            l15 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l35 = l2;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_b2cc7dbce0a7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
            'blk_3: {
                if s_i32_0 != 0 {
                    l6 = l0;
                    l7 = l3;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = l0;
            l10 = l3;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l9, l10, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = l3;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_2dfdce0dec87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l5)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    l13 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
    l14 = s_i32_0;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
    l16 = s_i32_0;
    l17 = 255i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, l17, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = l1;
            l19 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l18, l19, host)?;
            l20 = s_i64_0;
            l21 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l20, l21, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l22 = 0i32;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l23, l24, host)?;
                    l25 = s_i32_0;
                    l26 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l22)?;
                    ops::i32_store(vm, 0, l27, 4u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    s_i32_0 = l27;
                } else {
                    l28 = 1i32;
                    l29 = l0;
                    l30 = l1;
                    l31 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l30, l31, host)?;
                    l32 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l29, l32, host)?;
                    l33 = s_i32_0;
                    l34 = l1;
                    l35 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l34, l35, host)?;
                    l36 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l28)?;
                    ops::i32_store(vm, 0, l37, 4u32, l33)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = l37;
                }
            }
        } else {
            l38 = 1i32;
            l39 = l14;
            l40 = l1;
            l41 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l40, l41, host)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l38)?;
            ops::i32_store(vm, 0, l43, 4u32, l39)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            s_i32_0 = l43;
        }
    }
    l44 = s_i32_0;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_08da0b621310(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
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
            s_i32_0 = 1i32;
        } else {
            l5 = l0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 270i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l16 = s_i32_0;
    l18 = l1;
    l19 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l18, l19, host)?;
    l17 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l20 = l17;
            l21 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l20, l21, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l22 = l0;
            l23 = l17;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l22, l23, host)?;
            l24 = s_i32_0;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l25, host)?;
            l26 = s_i32_0;
            l27 = l26;
            l28 = 271i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l27, l28, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l29 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l16, host)?;
                    l30 = s_i32_0;
                    l31 = l17;
                    l32 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l31, l32, host)?;
                    l33 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                    ops::i32_store(vm, 0, l34, 4u32, l30)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    return Ok(l35);
                } else {
                }
            }
            l36 = l24;
            l37 = l26;
            l38 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l37, l38, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l39 = l17;
                    l40 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l39, l40, host)?;
                    l41 = s_i64_0;
                    l42 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l41, l42, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            l45 = l44;
                            l46 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l43)?;
                            ops::i32_store(vm, 0, l47, 4u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            return Ok(l48);
                        } else {
                        }
                    }
                    l49 = l0;
                    l50 = l17;
                    l51 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l50, l51, host)?;
                    l52 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l49, l52, host)?;
                    l36 = s_i32_0;
                    l53 = l17;
                    l54 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l53, l54, host)?;
                    l17 = s_i64_0;
                } else {
                    l55 = l17;
                    l56 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l55, l56, host)?;
                    l17 = s_i64_0;
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
            l57 = s_i64_0;
            l58 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l57, l58, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l36, 0u32)?;
                    l59 = s_i64_0;
                    l60 = 127i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l59, l60, host)?;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    l64 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l61)?;
                    ops::i32_store(vm, 0, l65, 4u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    return Ok(l66);
                } else {
                }
            }
            l67 = l16;
            s_i64_0 = ops::i64_load(vm, 0, l36, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, s_i64_0, host)?;
            l68 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l67, l68, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l69 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    l71 = l70;
    l72 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store8(vm, 0, l73, 0u32, l69)?;
    ops::i32_store(vm, 0, l73, 4u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    l74 = l73;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_4fb2f5731acb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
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
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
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
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = 5i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l7)?;
            ops::i32_store(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i64_store(vm, 0, l14, 16u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = l0;
    l17 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l18, host)?;
    l19 = s_i32_0;
    l20 = 260i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l19, l20, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = l0;
            l22 = l1;
            l23 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l22, l23, host)?;
            l24 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l21, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
            l26 = s_i32_0;
            l27 = 262i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, l27, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l28 = l0;
                    l29 = l1;
                    l30 = 3i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l29, l30, host)?;
                    l31 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l28, l31, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l32, host)?;
                    l33 = s_i32_0;
                    l34 = 263i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l33, l34, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l35 = 0i32;
            l36 = 0i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l36, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            l41 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l35)?;
            ops::i32_store(vm, 0, l42, 4u32, l38)?;
            ops::i32_store(vm, 0, l42, 8u32, l40)?;
            ops::i64_store(vm, 0, l42, 16u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    l44 = l0;
    l45 = l1;
    l46 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l45, l46, host)?;
    l47 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l44, l47, host)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 16i64, host)?;
    l49 = s_i32_0;
    l51 = l1;
    l52 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l51, l52, host)?;
    l50 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l53 = l50;
            l54 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l53, l54, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l55 = l0;
            l56 = l50;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l55, l56, host)?;
            l57 = s_i32_0;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l58, host)?;
            l59 = s_i32_0;
            l60 = l59;
            l61 = 261i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l60, l61, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l62 = 1i32;
                    l63 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l49, host)?;
                    l64 = s_i32_0;
                    l65 = l50;
                    l66 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l65, l66, host)?;
                    l67 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store8(vm, 0, l68, 0u32, l62)?;
                    ops::i32_store(vm, 0, l68, 4u32, l63)?;
                    ops::i32_store(vm, 0, l68, 8u32, l64)?;
                    ops::i64_store(vm, 0, l68, 16u32, l67)?;
                    l69 = l68;
                    return Ok(l69);
                } else {
                }
            }
            l70 = l59;
            l71 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, l71, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l72 = l50;
                    l73 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l72, l73, host)?;
                    l74 = s_i64_0;
                    l75 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l74, l75, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l76 = 0i32;
                            l77 = 0i64;
                            l78 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l77, l78, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            l81 = l80;
                            l82 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store8(vm, 0, l83, 0u32, l76)?;
                            ops::i32_store(vm, 0, l83, 4u32, l79)?;
                            ops::i32_store(vm, 0, l83, 8u32, l81)?;
                            ops::i64_store(vm, 0, l83, 16u32, l82)?;
                            l84 = l83;
                            return Ok(l84);
                        } else {
                        }
                    }
                    l85 = l49;
                    l86 = l0;
                    l87 = l50;
                    l88 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l87, l88, host)?;
                    l89 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l86, l89, host)?;
                    l90 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l85, l90, host)?;
                    l91 = l50;
                    l92 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l91, l92, host)?;
                    l50 = s_i64_0;
                } else {
                    l93 = l49;
                    l94 = l57;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l93, l94, host)?;
                    l95 = l50;
                    l96 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l95, l96, host)?;
                    l50 = s_i64_0;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l97 = 0i32;
    l98 = 0i64;
    l99 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l98, l99, host)?;
    l100 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
    l102 = l101;
    l103 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
    l104 = s_i32_0;
    ops::i32_store8(vm, 0, l104, 0u32, l97)?;
    ops::i32_store(vm, 0, l104, 4u32, l100)?;
    ops::i32_store(vm, 0, l104, 8u32, l102)?;
    ops::i64_store(vm, 0, l104, 16u32, l103)?;
    l105 = l104;
    return Ok(l105);
    }

    #[inline(never)]
    pub fn f_2df7788a6161(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l7)?;
            ops::i32_store(vm, 0, l13, 4u32, l8)?;
            ops::i32_store8(vm, 0, l13, 8u32, l9)?;
            ops::i32_store(vm, 0, l13, 12u32, l11)?;
            ops::i64_store(vm, 0, l13, 16u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = l0;
    l16 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
    l18 = s_i32_0;
    l19 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l20 = 0i32;
            l21 = 0i32;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l20)?;
            ops::i32_store(vm, 0, l26, 4u32, l21)?;
            ops::i32_store8(vm, 0, l26, 8u32, l22)?;
            ops::i32_store(vm, 0, l26, 12u32, l24)?;
            ops::i64_store(vm, 0, l26, 16u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    l28 = l0;
    l29 = l1;
    l30 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l29, l30, host)?;
    l31 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l28, l31, host)?;
    l32 = s_i32_0;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l33, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l34 = 0i32;
            l35 = 0i32;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            l39 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l34)?;
            ops::i32_store(vm, 0, l40, 4u32, l35)?;
            ops::i32_store8(vm, 0, l40, 8u32, l36)?;
            ops::i32_store(vm, 0, l40, 12u32, l38)?;
            ops::i64_store(vm, 0, l40, 16u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    l42 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l42, host)?;
    l43 = s_i32_0;
    l45 = l1;
    l46 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l45, l46, host)?;
    l44 = s_i64_0;
    l47 = 0i32;
    l48 = l0;
    l49 = l44;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l48, l49, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l50, host)?;
    l51 = s_i32_0;
    l52 = 11i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l51, l52, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l47 = 1i32;
            l53 = l44;
            l54 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l53, l54, host)?;
            l44 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 22i64, host)?;
    l55 = s_i32_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l56 = l44;
            l57 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l56, l57, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l58 = l0;
            l59 = l44;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l58, l59, host)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l60, host)?;
            l61 = s_i32_0;
            l62 = l61;
            l63 = 7i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l62, l63, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, l55, host)?;
                    l64 = s_i64_0;
                    l65 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l64, l65, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l66 = 0i32;
                            l67 = 0i32;
                            l68 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            l71 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store8(vm, 0, l72, 0u32, l66)?;
                            ops::i32_store(vm, 0, l72, 4u32, l67)?;
                            ops::i32_store8(vm, 0, l72, 8u32, l68)?;
                            ops::i32_store(vm, 0, l72, 12u32, l70)?;
                            ops::i64_store(vm, 0, l72, 16u32, l71)?;
                            l73 = l72;
                            return Ok(l73);
                        } else {
                            l74 = 1i32;
                            l75 = l43;
                            l76 = l47;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l55, host)?;
                            l77 = s_i32_0;
                            l78 = l44;
                            l79 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l78, l79, host)?;
                            l80 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l74)?;
                            ops::i32_store(vm, 0, l81, 4u32, l75)?;
                            ops::i32_store8(vm, 0, l81, 8u32, l76)?;
                            ops::i32_store(vm, 0, l81, 12u32, l77)?;
                            ops::i64_store(vm, 0, l81, 16u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l83 = l61;
            l84 = 127i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l83, l84, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l85 = l61;
                    l86 = 190i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l85, l86, host)?;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l87 = 0i32;
                    l88 = 0i32;
                    l89 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    l91 = l90;
                    l92 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l87)?;
                    ops::i32_store(vm, 0, l93, 4u32, l88)?;
                    ops::i32_store8(vm, 0, l93, 8u32, l89)?;
                    ops::i32_store(vm, 0, l93, 12u32, l91)?;
                    ops::i64_store(vm, 0, l93, 16u32, l92)?;
                    l94 = l93;
                    return Ok(l94);
                } else {
                }
            }
            l95 = l55;
            l96 = l61;
            l97 = 127i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l96, l97, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, s_i32_0, host)?;
            l98 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l95, l98, host)?;
            l99 = l44;
            l100 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l99, l100, host)?;
            l44 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l101 = 0i32;
    l102 = 0i32;
    l103 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l104 = s_i32_0;
    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
    l105 = l104;
    l106 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l107 = s_i32_0;
    ops::i32_store8(vm, 0, l107, 0u32, l101)?;
    ops::i32_store(vm, 0, l107, 4u32, l102)?;
    ops::i32_store8(vm, 0, l107, 8u32, l103)?;
    ops::i32_store(vm, 0, l107, 12u32, l105)?;
    ops::i64_store(vm, 0, l107, 16u32, l106)?;
    l108 = l107;
    return Ok(l108);
    }

    #[inline(never)]
    pub fn f_3a1d7e4c52ec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = -1i64;
    l2 = 288230376151711743i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 1i32)), 0u32)?;
            l9 = s_i32_0;
            'blk_3: {
                l10 = l3;
                l11 = l4;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, l11, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l12 = 0i32;
                        s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                        l13 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l14 = s_i32_0;
                        ops::i32_store8(vm, 0, l14, 0u32, l12)?;
                        ops::i32_store(vm, 0, l14, 4u32, l13)?;
                        l15 = l14;
                        return Ok(l15);
                    } else {
                    }
                }
                l16 = l4;
                l17 = 6i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
                l18 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l9, host)?;
                l19 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l19, host)?;
                l20 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l18, l20, host)?;
                l4 = s_i32_0;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l21 = 1i32;
    l22 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
    ops::i32_store(vm, 0, l23, 4u32, l22)?;
    l24 = l23;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_874dd732753d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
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
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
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
    let mut l107: i64 = 0i64;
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
    let mut l131: i64 = 0i64;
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
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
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
            s_i32_0 = 1i32;
        } else {
            l5 = l0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = l0;
    l17 = l1;
    l18 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, l18, host)?;
    l19 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l16, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l21 = s_i32_0;
            l22 = 199i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, l22, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 8u32)?;
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l23)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l29, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l31 = s_i64_0;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l31, l32, host)?;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            l36 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l33)?;
            ops::i32_store(vm, 0, l37, 4u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l39 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l39, host)?;
    l40 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l20, 16u32)?;
    l41 = s_i64_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            l42 = l41;
            l43 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l42, l43, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_8;
            }
            l44 = l0;
            l45 = l41;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l44, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l46, host)?;
            l47 = s_i32_0;
            l48 = 204i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l47, l48, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 15usize, l40, host)?;
                    l49 = s_i64_0;
                    l50 = l39;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l49, l50, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l51 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l40, host)?;
                            l52 = s_i32_0;
                            l53 = l41;
                            l54 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l53, l54, host)?;
                            l55 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store8(vm, 0, l56, 0u32, l51)?;
                            ops::i32_store(vm, 0, l56, 4u32, l52)?;
                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                            l57 = l56;
                            return Ok(l57);
                        } else {
                            l58 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            l60 = l59;
                            l61 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store8(vm, 0, l62, 0u32, l58)?;
                            ops::i32_store(vm, 0, l62, 4u32, l60)?;
                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                            l63 = l62;
                            return Ok(l63);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l64 = l41;
            l65 = 4i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l64, l65, host)?;
            l66 = s_i64_0;
            l67 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 18usize, l66, l67, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    l71 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l68)?;
                    ops::i32_store(vm, 0, l72, 4u32, l70)?;
                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    return Ok(l73);
                } else {
                }
            }
            l74 = l0;
            l75 = l41;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l74, l75, host)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l76, host)?;
            l77 = s_i32_0;
            l78 = l0;
            l79 = l41;
            l80 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l79, l80, host)?;
            l81 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l78, l81, host)?;
            l82 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l82, host)?;
            l83 = s_i32_0;
            l84 = l0;
            l85 = l41;
            l86 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l85, l86, host)?;
            l87 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l84, l87, host)?;
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l88, host)?;
            l89 = s_i32_0;
            l90 = l0;
            l91 = l41;
            l92 = 3i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l91, l92, host)?;
            l93 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l90, l93, host)?;
            l94 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l94, host)?;
            l95 = s_i32_0;
            l96 = l77;
            l97 = 127i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l96, l97, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l98 = l77;
                    l99 = 190i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l98, l99, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l100 = l83;
                            l101 = 127i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l100, l101, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l102 = l83;
                                    l103 = 190i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l102, l103, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    l104 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    l107 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store8(vm, 0, l108, 0u32, l104)?;
                    ops::i32_store(vm, 0, l108, 4u32, l106)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    l109 = l108;
                    return Ok(l109);
                } else {
                }
            }
            l110 = l77;
            l111 = 127i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l110, l111, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l112 = s_i32_0;
            l113 = l83;
            l114 = 127i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l113, l114, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l115 = s_i32_0;
            l116 = l40;
            l117 = l112;
            l118 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l117, l118, host)?;
            l119 = s_i32_0;
            l120 = l115;
            l121 = 4i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l120, l121, host)?;
            l122 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l119, l122, host)?;
            l123 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 26usize, l116, l123, host)?;
            l124 = l89;
            l125 = 195i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l124, l125, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l126 = l95;
                    l127 = 195i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l126, l127, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l128 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                            l130 = l129;
                            l131 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l132 = s_i32_0;
                            ops::i32_store8(vm, 0, l132, 0u32, l128)?;
                            ops::i32_store(vm, 0, l132, 4u32, l130)?;
                            ops::i64_store(vm, 0, l132, 8u32, l131)?;
                            l133 = l132;
                            return Ok(l133);
                        } else {
                        }
                    }
                } else {
                    l134 = l89;
                    l135 = 127i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l134, l135, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l136 = l89;
                            l137 = 190i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l136, l137, host)?;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l138 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l139 = s_i32_0;
                            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                            l140 = l139;
                            l141 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store8(vm, 0, l142, 0u32, l138)?;
                            ops::i32_store(vm, 0, l142, 4u32, l140)?;
                            ops::i64_store(vm, 0, l142, 8u32, l141)?;
                            l143 = l142;
                            return Ok(l143);
                        } else {
                        }
                    }
                    l144 = l89;
                    l145 = 127i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l144, l145, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                    l146 = s_i32_0;
                    l147 = l40;
                    l148 = l115;
                    l149 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l148, l149, host)?;
                    l150 = s_i32_0;
                    l151 = 4i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l150, l151, host)?;
                    l152 = s_i32_0;
                    l153 = l146;
                    l154 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l153, l154, host)?;
                    l155 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l152, l155, host)?;
                    l156 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 26usize, l147, l156, host)?;
                    l157 = l95;
                    l158 = 195i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l157, l158, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l159 = l95;
                            l160 = 127i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l159, l160, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l161 = l95;
                                    l162 = 190i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l161, l162, host)?;
                                }
                            }
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l163 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l164 = s_i32_0;
                                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                                    l165 = l164;
                                    l166 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l167 = s_i32_0;
                                    ops::i32_store8(vm, 0, l167, 0u32, l163)?;
                                    ops::i32_store(vm, 0, l167, 4u32, l165)?;
                                    ops::i64_store(vm, 0, l167, 8u32, l166)?;
                                    l168 = l167;
                                    return Ok(l168);
                                } else {
                                }
                            }
                            l169 = l95;
                            l170 = 127i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l169, l170, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                            l171 = s_i32_0;
                            l172 = l40;
                            l173 = l146;
                            l174 = 3i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l173, l174, host)?;
                            l175 = s_i32_0;
                            l176 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l175, l176, host)?;
                            l177 = s_i32_0;
                            l178 = l171;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l177, l178, host)?;
                            l179 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 26usize, l172, l179, host)?;
                        } else {
                        }
                    }
                }
            }
            l180 = l41;
            l181 = 4i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l180, l181, host)?;
            l41 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l182 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l183 = s_i32_0;
    ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
    ops::i32_store(vm, 0, l183, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l183, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
    l184 = l183;
    l185 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l186 = s_i32_0;
    ops::i32_store8(vm, 0, l186, 0u32, l182)?;
    ops::i32_store(vm, 0, l186, 4u32, l184)?;
    ops::i64_store(vm, 0, l186, 8u32, l185)?;
    l187 = l186;
    return Ok(l187);
    }

    #[inline(never)]
    pub fn f_dd8cba544858(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_7c7facfd4f1b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l0;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l4 = s_i64_0;
    l5 = l1;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_2762e8206727_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    let __t0 = l1;
    return dispatch.tail_step_p_i64_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_2762e8206727(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2762e8206727_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e818defb9d7c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            l4 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_99ed01acf87b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 1i32;
            l7 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l6)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_b00d8845b39a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l5 = s_i64_0;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l1;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i64_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store8(vm, 0, l10, 16u32, l9)?;
            s_i32_0 = l10;
        } else {
            l11 = 0i32;
            l12 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i64_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store8(vm, 0, l14, 16u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_43be9eb84c8c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l8 = s_i64_0;
    l9 = l8;
    l10 = -2147483648i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l8;
            l12 = 2147483647i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l11, l12, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l8, host)?;
            l14 = s_i32_0;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        } else {
            l17 = 0i32;
            l18 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
            ops::i32_store(vm, 0, l20, 4u32, l18)?;
            ops::i32_store8(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = l20;
        }
    }
    l21 = s_i32_0;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_65771b00fae0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
    l3 = s_i64_0;
    l4 = l2;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l2;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l8 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_c250eb859612_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l5, host)?;
    l6 = s_i32_0;
    let __t0 = l6;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_c250eb859612(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c250eb859612_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_02a16ba77a23_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    let __t0 = l1;
    let __t1 = l2;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_02a16ba77a23(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_02a16ba77a23_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9ac1833b3c8b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l2 = s_i32_0;
            l3 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            let __t0 = l2;
            let __t1 = l4;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
        } else {
            l5 = l0;
            let __t2 = l5;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_9ac1833b3c8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9ac1833b3c8b_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_670a7cc0317f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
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
            s_i32_0 = l6;
        } else {
            l7 = 1i32;
            l8 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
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
    pub fn f_c06aa065d7fb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, s_i64_0, host)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, s_i64_0, host)?;
    l6 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, s_i64_0, host)?;
    l7 = s_i64_0;
    l8 = l5;
    l9 = l6;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l8, l9, host)?;
    l10 = s_i64_0;
    l11 = l5;
    l12 = l7;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l11, l12, host)?;
    l13 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l10, l13, host)?;
    l14 = s_i64_0;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_e20e58a9b56e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, s_i64_0, host)?;
    l5 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, s_i64_0, host)?;
    l6 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, s_i64_0, host)?;
    l7 = s_i64_0;
    l8 = l6;
    l9 = l7;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l8, l9, host)?;
    l10 = s_i64_0;
    l11 = l5;
    l12 = l6;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l11, l12, host)?;
    l13 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l10, l13, host)?;
    l14 = s_i64_0;
    l15 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_90f1d49bfaff_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = l1;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    l7 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
    l8 = s_i32_0;
    l9 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
    l10 = s_i32_0;
    l11 = l8;
    l12 = l10;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
        }
    }
    l14 = l8;
    l15 = l10;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
    l16 = s_i32_0;
    l17 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
    l18 = s_i32_0;
    l19 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l18, l20, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l21 = l16;
            l22 = 0i64;
            l23 = i64::MIN;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l22, l23, host)?;
            l24 = s_i32_0;
            let __t0 = l21;
            let __t1 = l24;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 9usize, __t0, __t1);
        } else {
            l25 = l16;
            l26 = -1i64;
            l27 = 9223372036854775807i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l26, l27, host)?;
            l28 = s_i32_0;
            let __t2 = l25;
            let __t3 = l28;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 9usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_90f1d49bfaff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_90f1d49bfaff_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_376a2c9a1981(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = l1;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l6 = l1;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_5c247a65eb22(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l1;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, l12, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    l18 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l18, host)?;
    l19 = s_i32_0;
    l20 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
    l24 = s_i32_0;
    l25 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l25, host)?;
    l26 = s_i32_0;
    l27 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l27, host)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l26, l28, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l29 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
        } else {
            s_i32_0 = l24;
        }
    }
    l30 = s_i32_0;
    l31 = 1i32;
    l32 = l30;
    l33 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store8(vm, 0, l34, 0u32, l31)?;
    ops::i32_store(vm, 0, l34, 4u32, l32)?;
    ops::i32_store8(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_2157b05d0cf5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l1;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, l12, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    l18 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l18, host)?;
    l19 = s_i32_0;
    l20 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
    l24 = s_i32_0;
    l25 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l25, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l26 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l26, host)?;
        } else {
            s_i32_0 = l24;
        }
    }
    l27 = s_i32_0;
    l28 = 1i32;
    l29 = l27;
    l30 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l31 = s_i32_0;
    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
    ops::i32_store(vm, 0, l31, 4u32, l29)?;
    ops::i32_store8(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_a88477485f0e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            l9 = l6;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    l14 = l6;
                    l15 = l1;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
                    l16 = s_i32_0;
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 1i32;
                    l20 = l6;
                    l21 = l1;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l20, l21, host)?;
                    l22 = s_i32_0;
                    l23 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store8(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = l24;
                }
            }
        }
    }
    l25 = s_i32_0;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_d3479f39fe98(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 1i32;
            l9 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l8)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store8(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_35f6dd36a552(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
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
    let mut l51: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = l1;
    l10 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 1i32;
            l12 = l0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l16 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l17 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 4usize, l17, host)?;
    l18 = s_i64_0;
    l19 = l1;
    l20 = 64i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l20, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            l22 = l16;
            l23 = l1;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l22, l23, host)?;
            l24 = s_i64_0;
            l25 = l17;
            l26 = 64i32;
            l27 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l26, l27, host)?;
            l28 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 8usize, l25, l28, host)?;
            l29 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l24, l29, host)?;
            l30 = s_i64_0;
            l31 = l18;
            l32 = l1;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l31, l32, host)?;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 11usize, s_i64_0, host)?;
            l33 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i64_store(vm, 0, l34, 0u32, l30)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l21)?;
            ops::i32_store(vm, 0, l37, 4u32, l35)?;
            ops::i32_store8(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = l37;
        } else {
            l38 = l18;
            l39 = 63i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l38, l39, host)?;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 11usize, s_i64_0, host)?;
            l40 = s_i64_0;
            l41 = l1;
            l42 = 64i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l41, l42, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l43 = 1i32;
                    l44 = l17;
                    l45 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l43)?;
                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store8(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = l49;
                } else {
                    l50 = 1i32;
                    l51 = l18;
                    l52 = l1;
                    l53 = 64i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l52, l53, host)?;
                    l54 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l51, l54, host)?;
                    s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 11usize, s_i64_0, host)?;
                    l55 = s_i64_0;
                    l56 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = l57;
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l50)?;
                    ops::i32_store(vm, 0, l60, 4u32, l58)?;
                    ops::i32_store8(vm, 0, l60, 8u32, l59)?;
                    s_i32_0 = l60;
                }
            }
        }
    }
    l61 = s_i32_0;
    return Ok(l61);
    }

    #[inline(never)]
    pub fn f_57a7b2fb4363_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    let __t0 = l2;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_57a7b2fb4363(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_57a7b2fb4363_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3ac861ef9474(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l2 = l1;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l4 = l0;
                    l5 = l1;
                    l6 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l5, l6, host)?;
                    l7 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l7, host)?;
                    l8 = s_i32_0;
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l10 = l1;
            l11 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l10, l11, host)?;
            l1 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = l1;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l13 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l12, l13, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
        } else {
            l14 = l0;
            l15 = 0i64;
            l16 = l1;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l14, l15, l16, host)?;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_acba832c74f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l3, host)?;
    l4 = s_i64_0;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            l6 = l0;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_cf84e007e359(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_f79c1b16319d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            l3 = l0;
            l4 = 4294967295i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l5 = s_i32_0;
            l6 = l0;
            l7 = 32i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l6, l7, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
            l8 = s_i32_0;
            l9 = l8;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l11 = 0i32;
                    l12 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l13, 16u32, l12)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l11)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    l17 = l5;
                    l18 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 24i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l19, 16u32, l17)?;
                    ops::i32_store(vm, 0, l19, 20u32, l18)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l16)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
        }
    }
    l22 = s_i32_0;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_de6a2528be13(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = l0;
    l2 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            l3 = 0i32;
            l4 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_c9a571edbe1f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    let __t0 = l1;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_c9a571edbe1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c9a571edbe1f_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7c588c8f2699_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    l3 = 0i32;
    l4 = l1;
    l5 = 4294967295i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, l5, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l6 = s_i32_0;
    l7 = l1;
    l8 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l7, l8, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l9 = s_i32_0;
    l10 = l2;
    l11 = 4294967295i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l10, l11, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l12 = s_i32_0;
    l13 = l2;
    l14 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l13, l14, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l6)?;
    ops::i32_store(vm, 0, l16, 20u32, l9)?;
    ops::i32_store(vm, 0, l16, 24u32, l12)?;
    ops::i32_store(vm, 0, l16, 28u32, l15)?;
    l17 = l16;
    let __t0 = l3;
    let __t1 = l17;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_7c588c8f2699(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7c588c8f2699_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a0c4d6e38317_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l7 = s_i32_0;
    let __t0 = l6;
    let __t1 = l7;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_a0c4d6e38317(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a0c4d6e38317_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4cd0b81bb519_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i64;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 2usize, l0, host)?;
            l4 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, l4, host)?;
            l5 = s_i64_0;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l6, host)?;
            l7 = s_i32_0;
            l8 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            let __t0 = l8;
            let __t1 = l9;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 6usize, l0, host)?;
            l10 = s_i64_0;
            let __t2 = l10;
            return dispatch.tail_step_p_i64_ret_i32(c_map, 4usize, __t2);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_4cd0b81bb519(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4cd0b81bb519_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3f0c4f145627(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 4i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    l8 = l1;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l8, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l0;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l12 = s_i64_0;
    l13 = l1;
    l14 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l15 = l0;
            l16 = 1i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l17 = s_i64_0;
    l18 = l1;
    l19 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l20 = l0;
            l21 = 2i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l22 = s_i64_0;
    l23 = l1;
    l24 = 3i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l23, l24, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l25 = l0;
            l26 = 3i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l25, l26, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l27 = s_i64_0;
    l28 = 1i32;
    l29 = l12;
    l30 = l17;
    l31 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l30, l31, host)?;
    l32 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l29, l32, host)?;
    l33 = s_i64_0;
    l34 = l22;
    l35 = l27;
    l36 = 32i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l35, l36, host)?;
    l37 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l34, l37, host)?;
    l38 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l33, l38, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l40 = s_i32_0;
    ops::i32_store8(vm, 0, l40, 0u32, l28)?;
    ops::i32_store(vm, 0, l40, 4u32, l39)?;
    l41 = l40;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_1fa6376f396a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l2 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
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
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l13 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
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
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_de6708905a1c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = l8;
            l10 = 0i64;
            l11 = i64::MIN;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l14 = s_i32_0;
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store(vm, 0, l16, 4u32, l14)?;
                    ops::i32_store8(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = l16;
                } else {
                    l17 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l19 = 0i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l20 = s_i32_0;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                            ops::i32_store(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store8(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = l22;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                            l23 = s_i32_0;
                            let __t0 = l23;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
                        }
                    }
                }
            }
        } else {
            l24 = l8;
            let __t1 = l24;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t1);
        }
    }
    l25 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
    }

    #[inline(never)]
    pub fn f_de6708905a1c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_de6708905a1c_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8fdeea236ef1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i64_store(vm, 0, l6, 8u32, l4)?;
            ops::i32_store8(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l7 = s_i32_0;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        }
    }
    l8 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_8fdeea236ef1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8fdeea236ef1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_60dda59cb5be_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l7 = s_i32_0;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        }
    }
    l8 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_60dda59cb5be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_60dda59cb5be_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_639e4714cd6e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 1u32, l4)?;
            ops::i32_store8(vm, 0, l6, 2u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l7 = s_i32_0;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        }
    }
    l8 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_639e4714cd6e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_639e4714cd6e_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_762236bf623a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = 5i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, l5, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l6 = s_i32_0;
    l7 = l1;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 1i32)), 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l11, host)?;
                l12 = s_i64_0;
                l13 = 0i64;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l6, host)?;
                l14 = s_i64_0;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        l15 = l13;
                        l16 = l14;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_4;
                        }
                        l17 = l6;
                        l18 = l13;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l17, l18, host)?;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, s_i32_0, host)?;
                        l19 = s_i64_0;
                        l20 = 6i32;
                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l19, l20, host)?;
                        l21 = s_i64_0;
                        l22 = l12;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l21, l22, host)?;
                        l23 = s_i64_0;
                        l24 = l6;
                        l25 = l13;
                        l26 = l23;
                        l27 = 4294967295i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l26, l27, host)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, s_i64_0, host)?;
                        l28 = s_i32_0;
                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 13usize, l24, l25, l28, host)?;
                        l29 = l23;
                        l30 = 32i32;
                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 14usize, l29, l30, host)?;
                        l12 = s_i64_0;
                        l31 = l13;
                        l32 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l31, l32, host)?;
                        l13 = s_i64_0;
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                l33 = l12;
                l34 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l33, l34, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l35 = l6;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l12, host)?;
                        l36 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l35, l36, host)?;
                    } else {
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l37 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l6, host)?;
    l38 = s_i32_0;
    let __t0 = l37;
    let __t1 = l38;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 18usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_762236bf623a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_762236bf623a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_364b1dbaee10(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    l4 = l2;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = -1i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = l2;
    l8 = l3;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            return Ok(l9);
        } else {
        }
    }
    l10 = l2;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l11 = l10;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l13 = l10;
            l14 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l13, l14, host)?;
            l10 = s_i64_0;
            l15 = l0;
            l16 = l10;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
            l17 = s_i32_0;
            l18 = l1;
            l19 = l10;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l18, l19, host)?;
            l20 = s_i32_0;
            l21 = l17;
            l22 = l20;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l23 = -1i32;
                    return Ok(l23);
                } else {
                }
            }
            l24 = l17;
            l25 = l20;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l25, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l26 = 1i32;
                    return Ok(l26);
                } else {
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l27 = 0i32;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_544a7d6baff6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    l4 = l2;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            'blk_2: {
                if l2 != 0 {
                    s_i32_0 = -1i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if l2 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
                } else {
                    s_i32_0 = l8;
                }
            }
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_431ffa436a16(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_cbcfba845ae5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l2)?;
            ops::i32_store(vm, 0, l4, 4u32, l3)?;
            s_i32_0 = l4;
        }
    }
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_7e2c19972ab1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l3 = s_i32_0;
    ops::i32_store8(vm, 0, l3, 0u32, l1)?;
    ops::i32_store(vm, 0, l3, 4u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_017a9975513b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    l4 = l2;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l2;
        } else {
            s_i64_0 = l3;
        }
    }
    l6 = s_i64_0;
    l7 = l6;
    l8 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, l8, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l9 = s_i32_0;
    l10 = 0i64;
    l11 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l12 = l11;
            l13 = l6;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l14 = l11;
            l15 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l16 = l0;
                    l17 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l18 = s_i64_0;
            l19 = l11;
            l20 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l19, l20, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l21 = l1;
                    l22 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l23 = s_i64_0;
            l24 = l18;
            l25 = l23;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l24, l25, host)?;
            l26 = s_i64_0;
            l27 = l10;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l26, l27, host)?;
            l28 = s_i64_0;
            l29 = l9;
            l30 = l28;
            l31 = 4294967295i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l30, l31, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
            l32 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l29, l32, host)?;
            l33 = l28;
            l34 = 32i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 11usize, l33, l34, host)?;
            l10 = s_i64_0;
            l35 = l11;
            l36 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l35, l36, host)?;
            l11 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l37 = l10;
    l38 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l37, l38, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l39 = l9;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l10, host)?;
            l40 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l39, l40, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l9, host)?;
    l41 = s_i32_0;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_38523cae857f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l2, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            l8 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = l0;
            l10 = l6;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
            l11 = s_i64_0;
            l12 = l6;
            l13 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l12, l13, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l14 = l1;
                    l15 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l14, l15, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l16 = s_i64_0;
            l17 = l5;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, l17, host)?;
            l18 = s_i64_0;
            l19 = l11;
            l20 = l18;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l19, l20, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l21 = l4;
                    l22 = l11;
                    l23 = l18;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l22, l23, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                    l24 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l21, l24, host)?;
                    l5 = 0i64;
                } else {
                    l25 = l4;
                    l26 = l11;
                    l27 = 4294967296i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l26, l27, host)?;
                    l28 = s_i64_0;
                    l29 = l18;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l28, l29, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                    l30 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l25, l30, host)?;
                    l5 = 1i64;
                }
            }
            l31 = l6;
            l32 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l31, l32, host)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l4, host)?;
    l33 = s_i32_0;
    let __t0 = l33;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 12usize, __t0);
    }

    #[inline(never)]
    pub fn f_38523cae857f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_38523cae857f_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8ecb732b3635_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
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
            s_i32_0 = 1i32;
        } else {
            l6 = l3;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    l10 = 0i32;
    l11 = l2;
    l12 = l3;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, l12, host)?;
    l13 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l10, l13, host)?;
    l14 = s_i32_0;
    l15 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l16 = l15;
            l17 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l18 = l0;
            l19 = l15;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
            l20 = s_i64_0;
            l21 = 0i64;
            l22 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    l23 = l22;
                    l24 = l3;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l23, l24, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l25 = l15;
                    l26 = l22;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, l26, host)?;
                    l27 = s_i64_0;
                    l28 = l14;
                    l29 = l27;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l28, l29, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                    l30 = s_i64_0;
                    l31 = l30;
                    l32 = l20;
                    l33 = l1;
                    l34 = l22;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l33, l34, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                    l35 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l32, l35, host)?;
                    l36 = s_i64_0;
                    l37 = l21;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l36, l37, host)?;
                    l38 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l31, l38, host)?;
                    l39 = s_i64_0;
                    l40 = l14;
                    l41 = l27;
                    l42 = l39;
                    l43 = 4294967295i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l42, l43, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, s_i64_0, host)?;
                    l44 = s_i32_0;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 13usize, l40, l41, l44, host)?;
                    l45 = l39;
                    l46 = 32i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 14usize, l45, l46, host)?;
                    l21 = s_i64_0;
                    l47 = l22;
                    l48 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l47, l48, host)?;
                    l22 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l49 = l15;
            l50 = l3;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l49, l50, host)?;
            l51 = s_i64_0;
            l52 = l14;
            l53 = l51;
            l54 = l14;
            l55 = l51;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l54, l55, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
            l56 = s_i64_0;
            l57 = l21;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l56, l57, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, s_i64_0, host)?;
            l58 = s_i32_0;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 13usize, l52, l53, l58, host)?;
            l59 = l15;
            l60 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l59, l60, host)?;
            l15 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l14, host)?;
    l61 = s_i32_0;
    let __t0 = l61;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t0);
    }

    #[inline(never)]
    pub fn f_8ecb732b3635(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8ecb732b3635_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
