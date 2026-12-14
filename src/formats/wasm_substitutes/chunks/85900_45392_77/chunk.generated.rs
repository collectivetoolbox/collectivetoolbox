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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_77`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_71cf13a1fd2c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = l1;
            l8 = l2;
            l9 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t0 = l6;
            let __t1 = l7;
            let __t2 = l8;
            let __t3 = l9;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l0;
            l11 = l1;
            l12 = l2;
            l13 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t4 = l10;
            let __t5 = l11;
            let __t6 = l12;
            let __t7 = l13;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 3usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    l14 = l0;
    l15 = l1;
    l16 = l2;
    l17 = l3;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    let __t8 = l14;
    let __t9 = l15;
    let __t10 = l16;
    let __t11 = l17;
    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 4usize, __t8, __t9, __t10, __t11);
    }

    #[inline(never)]
    pub fn f_71cf13a1fd2c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_71cf13a1fd2c_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
