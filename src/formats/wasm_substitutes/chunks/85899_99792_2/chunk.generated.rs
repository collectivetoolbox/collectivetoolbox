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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    pub fn f_219349ead286(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_ge_s(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l2 = s_i32_0;
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l3 = s_i32_0;
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l2;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = 0i32;
            l6 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l7 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l8 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    pub fn f_c3c7d49d7993(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l2 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l2;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    pub fn f_3038b8330883(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_lt_s(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l3 = s_i64_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i64_0 = l2;
            l5 = s_i64_0;
            s_i32_0 = 0i32;
            l6 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i64_1 = l5;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l7;
        } else {
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i64_0 = 0i64;
            l9 = s_i64_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l10 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i64_1 = l9;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l12;
    return Ok(s_i32_0);
    }

    pub fn f_73ee12ff8555(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l2;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l8 = s_i64_0;
    s_i64_0 = l8;
    s_i64_1 = -2147483648i64;
    s_i32_0 = ops::i64_ge_s(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = l8;
            s_i64_1 = 2147483647i64;
            s_i32_0 = ops::i64_le_s(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l9 = s_i32_0;
            s_i64_0 = l8;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l10 = s_i32_0;
            s_i32_0 = 0i32;
            l11 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l9;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = l10;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = l11;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
        } else {
            s_i32_0 = 0i32;
            l13 = s_i32_0;
            s_i32_0 = 0i32;
            l14 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l15 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l16 = s_i32_0;
            s_i32_0 = l16;
            s_i32_1 = l13;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = l14;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = l15;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l17;
    return Ok(s_i32_0);
    }

    pub fn f_90e858e7ef85(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = l4;
    s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l3;
            s_i64_1 = l4;
            s_i32_0 = ops::i64_lt_s(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = l0;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = l1;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 0u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        }
    }
    l5 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l5;
    return Ok(s_i32_0);
    }

    pub fn f_677ada2d0b61(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_1 = __t1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    let __t3 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t3, host);
    }

    pub fn f_3f78dd825796(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    s_i32_1 = l3;
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, __t0, __t1, host);
    }

    pub fn f_726f1f345e51(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l2 = s_i32_0;
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l3 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l2;
            s_i32_1 = l3;
            let __t2 = s_i32_0;
            let __t3 = s_i32_1;
            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, __t2, __t3, host);
        } else {
            s_i32_0 = l0;
            l4 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            let __t4 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, __t4, host);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    pub fn f_d5a61cd759e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l2 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(3usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l2;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    pub fn f_f4c8ec638ca4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l4 = s_i64_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l5 = s_i64_0;
    s_i32_0 = l1;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l6 = s_i64_0;
    s_i64_0 = l4;
    s_i64_1 = l5;
    s_i64_0 = ops::i64_xor(s_i64_0, s_i64_1);
    s_i64_1 = l4;
    s_i64_2 = l6;
    s_i64_1 = ops::i64_xor(s_i64_1, s_i64_2);
    s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_ge_s(s_i64_0, s_i64_1);
    l7 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_057484a12048(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l4 = s_i64_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l5 = s_i64_0;
    s_i32_0 = l1;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l6 = s_i64_0;
    s_i64_0 = l5;
    s_i64_1 = l6;
    s_i64_0 = ops::i64_xor(s_i64_0, s_i64_1);
    s_i64_1 = l4;
    s_i64_2 = l5;
    s_i64_1 = ops::i64_xor(s_i64_1, s_i64_2);
    s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_ge_s(s_i64_0, s_i64_1);
    l7 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_5072c60db662(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l1;
            s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l3 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l3;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l4 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l5 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = l5;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l6 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = l5;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l7 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_1 = __t7;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = i64::MIN;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            l9 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l8;
            s_i32_1 = l9;
            let __t9 = s_i32_0;
            let __t10 = s_i32_1;
            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, __t9, __t10, host);
        } else {
            s_i32_0 = l7;
            l10 = s_i32_0;
            s_i64_0 = -1i64;
            s_i64_1 = 9223372036854775807i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l11 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l10;
            s_i32_1 = l11;
            let __t12 = s_i32_0;
            let __t13 = s_i32_1;
            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, __t12, __t13, host);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    pub fn f_149d577c8585(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = l1;
                    s_i32_1 = vm.get_i32(*g_map.get(3usize).ok_or(WasmTrap::Unreachable)?)?;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t2 = __call_res?;
                    s_i32_0 = __t2;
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
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_61dbe0011249(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = vm.get_i32(*g_map.get(3usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i32_1 = vm.get_i32(*g_map.get(4usize).ok_or(WasmTrap::Unreachable)?)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l9 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(5usize).ok_or(WasmTrap::Unreachable)?)?;
            l10 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l11;
            l12 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l12;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_1 = __t6;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l14 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_1 = __t10;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l14;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
        } else {
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = 1i32;
    l16 = s_i32_0;
    s_i32_0 = l15;
    l17 = s_i32_0;
    s_i32_0 = 0i32;
    l18 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l19 = s_i32_0;
    s_i32_0 = l19;
    s_i32_1 = l16;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l19;
    s_i32_1 = l17;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l19;
    s_i32_1 = l18;
    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l19;
    l20 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l20;
    return Ok(s_i32_0);
    }

    pub fn f_748cabfacefa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = vm.get_i32(*g_map.get(3usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i32_1 = vm.get_i32(*g_map.get(4usize).ok_or(WasmTrap::Unreachable)?)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l8 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l9 = s_i32_0;
            s_i32_0 = 0i32;
            l10 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l11;
            l12 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l12;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_1 = __t6;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l14 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l14;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
        } else {
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = 1i32;
    l16 = s_i32_0;
    s_i32_0 = l15;
    l17 = s_i32_0;
    s_i32_0 = 0i32;
    l18 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_0 = __t11;
    l19 = s_i32_0;
    s_i32_0 = l19;
    s_i32_1 = l16;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l19;
    s_i32_1 = l17;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l19;
    s_i32_1 = l18;
    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l19;
    l20 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l20;
    return Ok(s_i32_0);
    }

    pub fn f_1afabc2fa302(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            l4 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = l5;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l5;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l10 = s_i32_0;
                    s_i32_0 = l5;
                    s_i32_1 = l1;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    l11 = s_i32_0;
                    s_i32_0 = 0i32;
                    l12 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    l13 = s_i32_0;
                    s_i32_0 = l13;
                    s_i32_1 = l10;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l13;
                    s_i32_1 = l11;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l13;
                    s_i32_1 = l12;
                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l13;
                } else {
                    s_i32_0 = 1i32;
                    l14 = s_i32_0;
                    s_i32_0 = l5;
                    s_i32_1 = l1;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                    l15 = s_i32_0;
                    s_i32_0 = 0i32;
                    l16 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i32_0 = __t7;
                    l17 = s_i32_0;
                    s_i32_0 = l17;
                    s_i32_1 = l14;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l17;
                    s_i32_1 = l15;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l17;
                    s_i32_1 = l16;
                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l17;
                }
            }
        }
    }
    l18 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l18;
    return Ok(s_i32_0);
    }

    pub fn f_99f3bede8eaa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = 128i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = 1i32;
            l7 = s_i32_0;
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l8 = s_i32_0;
            s_i32_0 = 0i32;
            l9 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l7;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l8;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l9;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l11;
    return Ok(s_i32_0);
    }

    pub fn f_0ee6c6b1dc12(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = 128i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l8 = s_i32_0;
            s_i32_0 = l0;
            l9 = s_i32_0;
            s_i32_0 = 0i32;
            l10 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l11;
            l12 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l12;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l13 = s_i64_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l14 = s_i64_0;
    s_i64_0 = l14;
    l15 = s_i64_0;
    s_i32_0 = l1;
    s_i32_1 = 64i32;
    s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l16 = s_i32_0;
            s_i64_0 = l13;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_0 = __t2;
            s_i64_1 = l14;
            s_i32_2 = 64i32;
            s_i32_3 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_2 = __t3;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i64_1 = __t4;
            s_i64_0 = ops::i64_or(s_i64_0, s_i64_1);
            l17 = s_i64_0;
            s_i64_0 = l15;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i64_0 = __t5;
            l18 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l19 = s_i32_0;
            s_i32_0 = l19;
            s_i64_1 = l17;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l19;
            s_i64_1 = l18;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l19;
            l20 = s_i32_0;
            s_i32_0 = 0i32;
            l21 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l22 = s_i32_0;
            s_i32_0 = l22;
            s_i32_1 = l16;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = l20;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = l21;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l22;
        } else {
            s_i64_0 = l15;
            s_i32_1 = 63i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i64_0 = __t8;
            l23 = s_i64_0;
            s_i32_0 = l1;
            s_i32_1 = 64i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l24 = s_i32_0;
                    s_i64_0 = l14;
                    l25 = s_i64_0;
                    s_i64_0 = l23;
                    l26 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                    s_i64_1 = l25;
                    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                    s_i32_0 = l27;
                    s_i64_1 = l26;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l27;
                    l28 = s_i32_0;
                    s_i32_0 = 0i32;
                    l29 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                    s_i32_1 = l24;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = l28;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = l29;
                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l30;
                } else {
                    s_i32_0 = 1i32;
                    l31 = s_i32_0;
                    s_i64_0 = l15;
                    s_i32_1 = l1;
                    s_i32_2 = 64i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_1 = __t11;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, s_i64_0, s_i32_1, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i64_0 = __t12;
                    l32 = s_i64_0;
                    s_i64_0 = l23;
                    l33 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l34 = s_i32_0;
                    s_i32_0 = l34;
                    s_i64_1 = l32;
                    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                    s_i32_0 = l34;
                    s_i64_1 = l33;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l34;
                    l35 = s_i32_0;
                    s_i32_0 = 0i32;
                    l36 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l37 = s_i32_0;
                    s_i32_0 = l37;
                    s_i32_1 = l31;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l37;
                    s_i32_1 = l35;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l37;
                    s_i32_1 = l36;
                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l37;
                }
            }
        }
    }
    l38 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l38;
    return Ok(s_i32_0);
    }

    pub fn f_6d20b278db94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    let __t1 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, __t1, host);
    }

    pub fn f_fbc0cdc7a6b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_bd960f274245(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_594a92815f60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = l0;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_3bb7ef52507a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l2;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l2;
                    s_i64_2 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t0 = __call_res?;
                    s_i64_1 = __t0;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t1 = __call_res?;
                    s_i32_0 = __t1;
                    s_i32_1 = 0i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i64_0 = l2;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_0 = __t2;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = l2;
    s_i32_1 = l0;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
        } else {
            s_i32_0 = l0;
            s_i64_1 = 0i64;
            s_i64_2 = l2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_236bee680c54(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
        } else {
            s_i32_0 = l0;
            l4 = s_i32_0;
            s_i32_0 = l3;
            l5 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_18de65fff891(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_4f051003acf7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i64_0 = l0;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
        } else {
            s_i64_0 = l0;
            s_i64_1 = 4294967295i64;
            s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l2 = s_i32_0;
            s_i64_0 = l0;
            s_i32_1 = 32i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i64_0 = __t1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l3 = s_i32_0;
            s_i32_0 = l3;
            s_i32_1 = 0i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l4 = s_i32_0;
                    s_i32_0 = l2;
                    l5 = s_i32_0;
                    s_i32_0 = 20i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i32_0 = __t3;
                    l6 = s_i32_0;
                    s_i32_0 = l6;
                    s_i32_1 = l6;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l6;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l6;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l6;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l6;
                    s_i32_1 = l5;
                    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                    s_i32_0 = l6;
                    l7 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    l8 = s_i32_0;
                    s_i32_0 = l8;
                    s_i32_1 = l4;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l8;
                    s_i32_1 = l7;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l8;
                } else {
                    s_i32_0 = 0i32;
                    l9 = s_i32_0;
                    s_i32_0 = l2;
                    l10 = s_i32_0;
                    s_i32_0 = l3;
                    l11 = s_i32_0;
                    s_i32_0 = 24i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    l12 = s_i32_0;
                    s_i32_0 = l12;
                    s_i32_1 = l12;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = 2i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = 2i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = l10;
                    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = l11;
                    ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
                    s_i32_0 = l12;
                    l13 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                    l14 = s_i32_0;
                    s_i32_0 = l14;
                    s_i32_1 = l9;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l14;
                    s_i32_1 = l13;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l14;
                }
            }
        }
    }
    l15 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l15;
    return Ok(s_i32_0);
    }

    pub fn f_368a9119a47a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
        } else {
            s_i32_0 = 0i32;
            l2 = s_i32_0;
            s_i32_0 = l0;
            l3 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l4 = s_i32_0;
            s_i32_0 = l4;
            s_i32_1 = l4;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l4;
            l5 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l2;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_ebf0e842459a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 255i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    let __t0 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, __t0, host);
    }

    pub fn f_e3396083acbb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i64_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = 0i32;
    l4 = s_i32_0;
    s_i64_0 = l2;
    s_i64_1 = 4294967295i64;
    s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l5 = s_i32_0;
    s_i64_0 = l2;
    s_i32_1 = 32i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, s_i64_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i64_0 = __t1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l6 = s_i32_0;
    s_i64_0 = l3;
    s_i64_1 = 4294967295i64;
    s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l7 = s_i32_0;
    s_i64_0 = l3;
    s_i32_1 = 32i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, s_i64_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i64_0 = __t4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l8 = s_i32_0;
    s_i32_0 = 32i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l9 = s_i32_0;
    s_i32_0 = l9;
    s_i32_1 = l9;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = 4i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = 4i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = l5;
    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = l6;
    ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = l7;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l9;
    s_i32_1 = l8;
    ops::i32_store(vm, 0, s_i32_0, 28u32, s_i32_1)?;
    s_i32_0 = l9;
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l4;
    s_i32_1 = l10;
    let __t7 = s_i32_0;
    let __t8 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, __t7, __t8, host);
    }

    pub fn f_b384d46ef2ff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l4 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l4;
    s_i32_1 = l5;
    let __t3 = s_i32_0;
    let __t4 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, __t3, __t4, host);
    }

    pub fn f_85db74bf92ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i64_0 = l0;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_lt_s(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = 0i64;
            s_i64_1 = l0;
            s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
            l2 = s_i64_0;
            s_i64_0 = l2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l3 = s_i32_0;
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l3;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            s_i32_1 = l5;
            let __t1 = s_i32_0;
            let __t2 = s_i32_1;
            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, host);
        } else {
            s_i64_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i64(vm, c_map, 3usize, s_i64_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i64_0 = __t3;
            l6 = s_i64_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l6;
            let __t4 = s_i64_0;
            return dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, __t4, host);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    pub fn f_94304ed4fd8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 4i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l2;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l7 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 1i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l8 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 2i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = 2i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l9 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 3i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = 3i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l10 = s_i64_0;
    s_i32_0 = 1i32;
    l11 = s_i32_0;
    s_i64_0 = l7;
    s_i64_1 = l8;
    s_i32_2 = 32i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i64_1 = __t5;
    s_i64_0 = ops::i64_or(s_i64_0, s_i64_1);
    s_i64_1 = l9;
    s_i64_2 = l10;
    s_i32_3 = 32i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, s_i64_2, s_i32_3, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i64_2 = __t6;
    s_i64_1 = ops::i64_or(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l12 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_1 = l11;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i32_1 = l12;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l13;
    l14 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l14;
    return Ok(s_i32_0);
    }

    pub fn f_7092311c6bd9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l2 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l2;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l7 = s_i32_0;
    s_i32_0 = l7;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l8 = s_i32_0;
            s_i32_0 = l7;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = 0i32;
            l10 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l11;
        } else {
            s_i32_0 = 0i32;
            l12 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l13 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l14 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = l12;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l14;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l16;
    return Ok(s_i32_0);
    }

    pub fn f_cd5cf7cf9ee9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l8 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l8;
            s_i64_1 = 0i64;
            s_i64_2 = i64::MIN;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_1 = __t2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l9 = s_i32_0;
                    s_i32_0 = vm.get_i32(*g_map.get(3usize).ok_or(WasmTrap::Unreachable)?)?;
                    l10 = s_i32_0;
                    s_i32_0 = 0i32;
                    l11 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    l12 = s_i32_0;
                    s_i32_0 = l12;
                    s_i32_1 = l9;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = l10;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l12;
                    s_i32_1 = l11;
                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l12;
                } else {
                    s_i32_0 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    l13 = s_i32_0;
                    s_i32_0 = l13;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l14 = s_i32_0;
                            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                            l15 = s_i32_0;
                            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
                            l16 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_0 = __t6;
                            l17 = s_i32_0;
                            s_i32_0 = l17;
                            s_i32_1 = l14;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l17;
                            s_i32_1 = l15;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l17;
                            s_i32_1 = l16;
                            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l17;
                        } else {
                            s_i32_0 = l13;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l18 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l18;
                            let __t7 = s_i32_0;
                            return dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, __t7, host);
                        }
                    }
                }
            }
        } else {
            s_i32_0 = l8;
            l19 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l19;
            let __t8 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, __t8, host);
        }
    }
    l20 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l20;
    return Ok(s_i32_0);
    }

    pub fn f_b19fc4701fe5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i64_0 = 0i64;
            l4 = s_i64_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i64_1 = l4;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            let __t2 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t2, host);
        }
    }
    l8 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l8;
    return Ok(s_i32_0);
    }

    pub fn f_905e32507202(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            let __t2 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t2, host);
        }
    }
    l8 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l8;
    return Ok(s_i32_0);
    }

    pub fn f_db917305d06d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 4i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 1u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 2u32, s_i32_1)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            let __t2 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t2, host);
        }
    }
    l8 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l8;
    return Ok(s_i32_0);
    }

    pub fn f_50b78823260c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 5i64;
    s_i64_0 = ops::i64_div_u(s_i64_0, s_i64_1)?;
    s_i64_1 = 2i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l1;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = 0i32;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l5;
            s_i32_1 = l7;
            s_i32_2 = 1i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i32_0 = l8;
                s_i32_1 = 255i32;
                s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                l9 = s_i64_0;
                s_i64_0 = 0i64;
                l10 = s_i64_0;
                s_i32_0 = l3;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                l11 = s_i64_0;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        s_i64_0 = l10;
                        s_i64_1 = l11;
                        s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                        if s_i32_0 != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = l3;
                        s_i64_1 = l10;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                        vm.exit_call();
                        let __t2 = __call_res?;
                        s_i32_0 = __t2;
                        s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                        s_i32_1 = 6i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_0, s_i32_1, host);
                        vm.exit_call();
                        let __t3 = __call_res?;
                        s_i64_0 = __t3;
                        s_i64_1 = l9;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                        vm.exit_call();
                        let __t4 = __call_res?;
                        s_i64_0 = __t4;
                        l12 = s_i64_0;
                        s_i32_0 = l3;
                        s_i64_1 = l10;
                        s_i64_2 = l12;
                        s_i64_3 = 4294967295i64;
                        s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_2, host);
                        vm.exit_call();
                        let __t5 = __call_res?;
                        s_i32_2 = __t5;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i64_1, s_i32_2, host);
                        vm.exit_call();
                        __call_res?;
                        s_i64_0 = l12;
                        s_i32_1 = 32i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 7usize, s_i64_0, s_i32_1, host);
                        vm.exit_call();
                        let __t6 = __call_res?;
                        s_i64_0 = __t6;
                        l9 = s_i64_0;
                        s_i64_0 = l10;
                        s_i64_1 = 1i64;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                        vm.exit_call();
                        let __t7 = __call_res?;
                        s_i64_0 = __t7;
                        l10 = s_i64_0;
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                s_i64_0 = l9;
                s_i64_1 = 0i64;
                s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l3;
                        s_i64_1 = l9;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host);
                        vm.exit_call();
                        let __t8 = __call_res?;
                        s_i32_1 = __t8;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                    } else {
                    }
                }
            }
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l7 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l0;
    l13 = s_i32_0;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    l14 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l13;
    s_i32_1 = l14;
    let __t10 = s_i32_0;
    let __t11 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, __t10, __t11, host);
    }

    pub fn f_49bdd9e39fc2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l4 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = l4;
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = -1i32;
            l5 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l5;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l3;
    s_i64_1 = l4;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l3;
    l7 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l7;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i64_0 = l7;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i64_0 = __t0;
            l7 = s_i64_0;
            s_i32_0 = l0;
            s_i64_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l8 = s_i32_0;
            s_i32_0 = l1;
            s_i64_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l9 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l9;
            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = -1i32;
                    l10 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l10;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l8;
            s_i32_1 = l9;
            s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l11 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l11;
                    return Ok(s_i32_0);
                } else {
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = 0i32;
    l12 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l12;
    return Ok(s_i32_0);
    }

    pub fn f_734824036ea3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = l4;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = -1i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
        } else {
            s_i32_0 = l0;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = l1;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = l3;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t1 = __call_res?;
                    s_i32_0 = __t1;
                } else {
                    s_i32_0 = l5;
                }
            }
        }
    }
    l6 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l6;
    return Ok(s_i32_0);
    }

    pub fn f_125de85fcb68(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_lt_s(s_i32_0, s_i32_1);
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_10e7f8845173(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_le_s(s_i32_0, s_i32_1);
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_04554787e375(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_gt_s(s_i32_0, s_i32_1);
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_b69cfde3a468(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_ge_s(s_i32_0, s_i32_1);
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_4e813f48e76e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
        } else {
            s_i32_0 = l0;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            l2 = s_i32_0;
            s_i32_0 = l0;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l4 = s_i32_0;
            s_i32_0 = l4;
            s_i32_1 = l2;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l4;
        }
    }
    l5 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l5;
    return Ok(s_i32_0);
    }

    pub fn f_5fd6ba1bcf9a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = 0i32;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = l2;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l4;
    s_i32_1 = l3;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l4;
    l5 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l5;
    return Ok(s_i32_0);
    }

    pub fn f_169e59dde1f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l4 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = l4;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l3;
        } else {
            s_i64_0 = l4;
        }
    }
    l5 = s_i64_0;
    s_i64_0 = l5;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l6 = s_i32_0;
    s_i64_0 = 0i64;
    l7 = s_i64_0;
    s_i64_0 = 0i64;
    l8 = s_i64_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l8;
            s_i64_1 = l5;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i64_0 = l8;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t2 = __call_res?;
                    s_i32_0 = __t2;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l9 = s_i64_0;
            s_i64_0 = l8;
            s_i64_1 = l4;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = l1;
                    s_i64_1 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i32_0 = __t3;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l10 = s_i64_0;
            s_i64_0 = l9;
            s_i64_1 = l10;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i64_0 = __t4;
            s_i64_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i64_0 = __t5;
            l11 = s_i64_0;
            s_i32_0 = l6;
            s_i64_1 = l11;
            s_i64_2 = 4294967295i64;
            s_i64_1 = ops::i64_and(s_i64_1, s_i64_2);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_1 = __t6;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l11;
            s_i32_1 = 32i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i64_0 = __t7;
            l7 = s_i64_0;
            s_i64_0 = l8;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i64_0 = __t8;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i64_0 = l7;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i64_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_1, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_1 = __t9;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
        } else {
        }
    }
    s_i32_0 = l6;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l12 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l12;
    return Ok(s_i32_0);
    }

    pub fn f_dde458c8df34(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l4 = s_i64_0;
    s_i64_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l5 = s_i32_0;
    s_i64_0 = 0i64;
    l6 = s_i64_0;
    s_i64_0 = 0i64;
    l7 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l7;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            l8 = s_i64_0;
            s_i64_0 = l7;
            s_i64_1 = l4;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l1;
                    s_i64_1 = l7;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t2 = __call_res?;
                    s_i32_0 = __t2;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            s_i64_1 = l6;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i64_0 = __t3;
            l9 = s_i64_0;
            s_i64_0 = l8;
            s_i64_1 = l9;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    s_i64_1 = l8;
                    s_i64_2 = l9;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i64_1 = __t4;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_1 = __t5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = 0i64;
                    l6 = s_i64_0;
                } else {
                    s_i32_0 = l5;
                    s_i64_1 = l8;
                    s_i64_2 = 4294967296i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i64_1 = __t6;
                    s_i64_2 = l9;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i64_1 = __t7;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_1 = __t8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = 1i64;
                    l6 = s_i64_0;
                }
            }
            s_i64_0 = l7;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i64_0 = __t9;
            l7 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l5;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l10 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    let __t11 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, __t11, host);
    }

    pub fn f_fd5a7246df5c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l4 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_0 = l4;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l5;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 0i32;
    s_i64_1 = l3;
    s_i64_2 = l4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i64_1 = __t1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l7 = s_i32_0;
    s_i64_0 = 0i64;
    l8 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l8;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l0;
            s_i64_1 = l8;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            l9 = s_i64_0;
            s_i64_0 = 0i64;
            l10 = s_i64_0;
            s_i64_0 = 0i64;
            l11 = s_i64_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l11;
                    s_i64_1 = l4;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_5;
                    }
                    s_i64_0 = l8;
                    s_i64_1 = l11;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i64_0 = __t4;
                    l12 = s_i64_0;
                    s_i32_0 = l7;
                    s_i64_1 = l12;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    l13 = s_i64_0;
                    s_i64_0 = l13;
                    s_i64_1 = l9;
                    s_i32_2 = l1;
                    s_i64_3 = l11;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_2, s_i64_3, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_2 = __t6;
                    s_i64_2 = ops::i64_extend_i32_u(s_i32_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i64_1 = __t7;
                    s_i64_2 = l10;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i64_1 = __t8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i64_0 = __t9;
                    l14 = s_i64_0;
                    s_i32_0 = l7;
                    s_i64_1 = l12;
                    s_i64_2 = l14;
                    s_i64_3 = 4294967295i64;
                    s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_2 = __t10;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l14;
                    s_i32_1 = 32i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 9usize, s_i64_0, s_i32_1, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i64_0 = __t11;
                    l10 = s_i64_0;
                    s_i64_0 = l11;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i64_0 = __t12;
                    l11 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i64_0 = l8;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i64_0 = __t13;
            l15 = s_i64_0;
            s_i32_0 = l7;
            s_i64_1 = l15;
            s_i32_2 = l7;
            s_i64_3 = l15;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_2, s_i64_3, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_2 = __t14;
            s_i64_2 = ops::i64_extend_i32_u(s_i32_2);
            s_i64_3 = l10;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_2, s_i64_3, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i64_2 = __t15;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_2 = __t16;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l8;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i64_0 = __t17;
            l8 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = l7;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    l16 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l16;
    let __t19 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, __t19, host);
    }

    pub fn f_fdf3bbe14b92(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = l4;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            l7 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l6;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l8 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            s_i32_1 = l8;
            let __t1 = s_i32_0;
            let __t2 = s_i32_1;
            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, host);
        } else {
            s_i32_0 = l5;
            s_i32_1 = l6;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = 0i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                } else {
                    s_i32_0 = l9;
                    s_i32_1 = 0i32;
                    s_i32_0 = ops::i32_gt_s(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l3;
                            l10 = s_i32_0;
                            s_i32_0 = l5;
                            s_i32_1 = l6;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i32_0 = __t4;
                            l11 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l10;
                            s_i32_1 = l11;
                            let __t5 = s_i32_0;
                            let __t6 = s_i32_1;
                            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t5, __t6, host);
                        } else {
                            s_i32_0 = l4;
                            l12 = s_i32_0;
                            s_i32_0 = l6;
                            s_i32_1 = l5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l13 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l12;
                            s_i32_1 = l13;
                            let __t8 = s_i32_0;
                            let __t9 = s_i32_1;
                            return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t8, __t9, host);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    l14 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l14;
    return Ok(s_i32_0);
    }

    pub fn f_af8c4880c802(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l4 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    s_i32_1 = l4;
    let __t1 = s_i32_0;
    let __t2 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, host);
    }

    pub fn f_fbec233764ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load8_u(vm, 0, s_i32_1, 0u32)?;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    l3 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l4 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    s_i32_1 = l4;
    let __t1 = s_i32_0;
    let __t2 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, host);
    }

    pub fn f_2bc78862157f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i32_0 = l0;
    s_i64_1 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l3;
    l5 = s_i64_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l5;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i64_0 = l5;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i64_0 = __t1;
            l5 = s_i64_0;
            s_i32_0 = l0;
            s_i64_1 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l6 = s_i32_0;
            s_i32_0 = l1;
            s_i64_1 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l7 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l7;
            s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l8 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l8;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l6;
            s_i32_1 = l7;
            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l9 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l9;
                    return Ok(s_i32_0);
                } else {
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = 1i32;
    l10 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_6b6e5177c73c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_lt_s(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l4 = s_i32_0;
            s_i32_0 = l4;
            s_i32_1 = l4;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l4;
            l5 = s_i32_0;
            s_i32_0 = l0;
            l6 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l8;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l9 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l10;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l10;
            l11 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l12;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l12;
            l13 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l15;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l16 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l17 = s_i64_0;
    s_i64_0 = l17;
    s_i64_1 = 1i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            l18 = s_i64_0;
            s_i32_0 = 0i32;
            s_i64_1 = l16;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l19 = s_i32_0;
            s_i64_0 = 0i64;
            l20 = s_i64_0;
            s_i64_0 = l16;
            l21 = s_i64_0;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l21;
                    s_i64_1 = 0i64;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i64_0 = __t8;
                    l21 = s_i64_0;
                    s_i64_0 = l20;
                    s_i32_1 = 32i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, s_i64_0, s_i32_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i64_0 = __t9;
                    s_i32_1 = l0;
                    s_i64_2 = l21;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_1, s_i64_2, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_1 = __t10;
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i64_0 = ops::i64_or(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                    s_i32_0 = l19;
                    s_i64_1 = l21;
                    s_i64_2 = l22;
                    s_i64_3 = l18;
                    s_i64_2 = ops::i64_div_u(s_i64_2, s_i64_3)?;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_2 = __t11;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l22;
                    s_i64_1 = l18;
                    s_i64_0 = ops::i64_rem_u(s_i64_0, s_i64_1)?;
                    l20 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            s_i64_0 = l20;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    l23 = s_i32_0;
                    s_i32_0 = l23;
                    s_i32_1 = l23;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l23;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l23;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l23;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l23;
                } else {
                    s_i64_0 = l20;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l24 = s_i32_0;
                    s_i32_0 = 20i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l25 = s_i32_0;
                    s_i32_0 = l25;
                    s_i32_1 = l25;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l25;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l25;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l25;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l25;
                    s_i32_1 = l24;
                    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            s_i32_0 = l19;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_0 = __t15;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_0 = __t16;
            l27 = s_i32_0;
            s_i32_0 = l26;
            l28 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            l29 = s_i32_0;
            s_i32_0 = l29;
            s_i32_1 = l27;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i32_1 = l28;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l29;
            l30 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l30;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 0i32;
    s_i64_1 = l16;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    l31 = s_i32_0;
    s_i32_0 = 0i32;
    s_i64_1 = l17;
    s_i64_2 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i64_1 = __t19;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_0 = __t20;
    l32 = s_i32_0;
    s_i32_0 = l0;
    s_i64_1 = l16;
    s_i64_2 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i64_1 = __t21;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t22 = __call_res?;
    s_i32_0 = __t22;
    l33 = s_i32_0;
    s_i32_0 = 32i32;
    s_i32_1 = l33;
    s_i32_1 = ops::i32_clz(s_i32_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t23 = __call_res?;
    s_i32_0 = __t23;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l34 = s_i64_0;
    s_i64_0 = l16;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t24 = __call_res?;
    s_i64_0 = __t24;
    s_i64_1 = 32i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t25 = __call_res?;
    s_i64_0 = __t25;
    s_i64_1 = l34;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t26 = __call_res?;
    s_i64_0 = __t26;
    l35 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l35;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_7;
            }
            s_i64_0 = l35;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i64_0 = __t27;
            l35 = s_i64_0;
            s_i64_0 = l35;
            s_i32_1 = 5i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 14usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i64_0 = __t28;
            l36 = s_i64_0;
            s_i64_0 = l35;
            s_i64_1 = 31i64;
            s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_0 = __t29;
            l37 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l36;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            s_i32_1 = l37;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_0 = __t31;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            l38 = s_i32_0;
            s_i32_0 = l38;
            l39 = s_i32_0;
            s_i64_0 = 0i64;
            l40 = s_i64_0;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l40;
                    s_i64_1 = l17;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = l32;
                    s_i64_1 = l40;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                    s_i32_1 = 31i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    l42 = s_i32_0;
                    s_i32_0 = l32;
                    s_i64_1 = l40;
                    s_i32_2 = l41;
                    s_i32_3 = 2147483647i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 1i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_2, s_i32_3, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_2 = __t34;
                    s_i32_3 = l39;
                    s_i32_2 = ops::i32_or(s_i32_2, s_i32_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l42;
                    l39 = s_i32_0;
                    s_i64_0 = l40;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i64_0 = __t35;
                    l40 = s_i64_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = l32;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i64_0 = 0i64;
                    l43 = s_i64_0;
                    s_i64_0 = 0i64;
                    l44 = s_i64_0;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            s_i64_0 = l44;
                            s_i64_1 = l17;
                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            if s_i32_0 != 0 {
                                break 'blk_12;
                            }
                            s_i32_0 = l32;
                            s_i64_1 = l44;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t37 = __call_res?;
                            s_i32_0 = __t37;
                            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                            l45 = s_i64_0;
                            s_i32_0 = l1;
                            s_i64_1 = l44;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t38 = __call_res?;
                            s_i32_0 = __t38;
                            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                            s_i64_1 = l43;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t39 = __call_res?;
                            s_i64_0 = __t39;
                            l46 = s_i64_0;
                            s_i64_0 = l45;
                            s_i64_1 = l46;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l32;
                                    s_i64_1 = l44;
                                    s_i64_2 = l45;
                                    s_i64_3 = l46;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_2, s_i64_3, host);
                                    vm.exit_call();
                                    let __t40 = __call_res?;
                                    s_i64_2 = __t40;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host);
                                    vm.exit_call();
                                    let __t41 = __call_res?;
                                    s_i32_2 = __t41;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = 0i64;
                                    l43 = s_i64_0;
                                } else {
                                    s_i32_0 = l32;
                                    s_i64_1 = l44;
                                    s_i64_2 = l45;
                                    s_i64_3 = 4294967296i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_2, s_i64_3, host);
                                    vm.exit_call();
                                    let __t42 = __call_res?;
                                    s_i64_2 = __t42;
                                    s_i64_3 = l46;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_2, s_i64_3, host);
                                    vm.exit_call();
                                    let __t43 = __call_res?;
                                    s_i64_2 = __t43;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host);
                                    vm.exit_call();
                                    let __t44 = __call_res?;
                                    s_i32_2 = __t44;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = 1i64;
                                    l43 = s_i64_0;
                                }
                            }
                            s_i64_0 = l44;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t45 = __call_res?;
                            s_i64_0 = __t45;
                            l44 = s_i64_0;
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    s_i32_0 = l32;
                    s_i64_1 = l17;
                    s_i32_2 = l32;
                    s_i64_3 = l17;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, s_i32_2, s_i64_3, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_2 = __t46;
                    s_i64_2 = ops::i64_extend_i32_u(s_i32_2);
                    s_i64_3 = l43;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t47 = __call_res?;
                    s_i64_2 = __t47;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_2, host);
                    vm.exit_call();
                    let __t48 = __call_res?;
                    s_i32_2 = __t48;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l31;
                    s_i64_1 = l36;
                    s_i32_2 = l31;
                    s_i64_3 = l36;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, s_i32_2, s_i64_3, host);
                    vm.exit_call();
                    let __t49 = __call_res?;
                    s_i32_2 = __t49;
                    s_i32_3 = 1i32;
                    s_i32_4 = l37;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_3, s_i32_4, host);
                    vm.exit_call();
                    let __t50 = __call_res?;
                    s_i32_3 = __t50;
                    s_i32_2 = ops::i32_or(s_i32_2, s_i32_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = l31;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
    vm.exit_call();
    let __t51 = __call_res?;
    s_i32_0 = __t51;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
    vm.exit_call();
    let __t52 = __call_res?;
    s_i32_0 = __t52;
    l47 = s_i32_0;
    s_i32_0 = l32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
    vm.exit_call();
    let __t53 = __call_res?;
    s_i32_0 = __t53;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
    vm.exit_call();
    let __t54 = __call_res?;
    s_i32_0 = __t54;
    l48 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t55 = __call_res?;
    s_i32_0 = __t55;
    l49 = s_i32_0;
    s_i32_0 = l49;
    s_i32_1 = l47;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l49;
    s_i32_1 = l48;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l49;
    l50 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l50;
    return Ok(s_i32_0);
    }

    pub fn f_19fb7e40e4fb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l8 = s_i32_0;
    s_i32_0 = 1i32;
    l9 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load8_u(vm, 0, s_i32_1, 0u32)?;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    s_i32_1 = l8;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l10 = s_i32_0;
    s_i32_0 = 0i32;
    l11 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l12 = s_i32_0;
    s_i32_0 = l12;
    s_i32_1 = l9;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l12;
    s_i32_1 = l10;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l12;
    s_i32_1 = l11;
    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l12;
    l13 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l13;
    return Ok(s_i32_0);
    }

    pub fn f_00569236864b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l8 = s_i32_0;
    s_i32_0 = 1i32;
    l9 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = l8;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l10 = s_i32_0;
    s_i32_0 = 0i32;
    l11 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l12 = s_i32_0;
    s_i32_0 = l12;
    s_i32_1 = l9;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l12;
    s_i32_1 = l10;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l12;
    s_i32_1 = l11;
    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l12;
    l13 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l13;
    return Ok(s_i32_0);
    }

    pub fn f_f214b63b3a61(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            l4 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = l5;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_1 = __t1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = 1i32;
            l10 = s_i32_0;
            s_i32_0 = l5;
            l11 = s_i32_0;
            s_i32_0 = 0i32;
            l12 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l13 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = l12;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l14;
    return Ok(s_i32_0);
    }

    pub fn f_31f6979e5c33(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l4 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l4;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l3;
            s_i32_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = l4;
            l3 = s_i32_0;
            s_i32_0 = l5;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l4 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = 0i32;
    l6 = s_i32_0;
    s_i32_0 = l3;
    l7 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l6;
    s_i32_1 = l7;
    let __t1 = s_i32_0;
    let __t2 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, host);
    }

    pub fn f_47f8b0abb248(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = 1i32;
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_3cc261890444(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = 1i32;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_a97dc062c945(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    l3 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_095faf36117b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i64_0 = 1114112i64;
    s_i32_1 = l0;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l2 = s_i64_0;
    s_i64_0 = 0i64;
    l3 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i64_1 = l2;
    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
    s_i32_0 = l4;
    s_i64_1 = l3;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l4;
    l5 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l5;
    return Ok(s_i32_0);
    }

    pub fn f_16f176dabba4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i64_0 = 2228224i64;
    s_i32_1 = l0;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l2 = s_i64_0;
    s_i64_0 = 0i64;
    l3 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i64_1 = l2;
    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
    s_i32_0 = l4;
    s_i64_1 = l3;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l4;
    l5 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l5;
    return Ok(s_i32_0);
    }

    pub fn f_a591fc1fb7ad(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 517i32;
        } else {
            s_i32_0 = 518i32;
        }
    }
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    let __t0 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, __t0, host);
    }

    pub fn f_1c9ab530b7b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i64_1 = 1114112i64;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                    s_i64_1 = 2228223i64;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_67f1b518f3de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i64_1 = 1114112i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i64_0 = __t1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
        } else {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
        }
    }
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_959338199f02(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i64_1 = 2228224i64;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                    s_i64_1 = 3342335i64;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_f009a9dde54e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i64_1 = 2228224i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i64_0 = __t1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
        } else {
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
        }
    }
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_a40656734afd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i64_0;
    s_i32_0 = l0;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l2;
            s_i64_1 = 127i64;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_0 = 1i64;
                } else {
                    s_i64_0 = l2;
                    s_i64_1 = 2047i64;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 2i64;
                        } else {
                            s_i64_0 = l2;
                            s_i64_1 = 65535i64;
                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 3i64;
                                } else {
                                    s_i64_0 = l2;
                                    s_i64_1 = 2097151i64;
                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 4i64;
                                        } else {
                                            s_i64_0 = l2;
                                            s_i64_1 = 67108863i64;
                                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 5i64;
                                                } else {
                                                    s_i64_0 = l2;
                                                    s_i64_1 = 2147483647i64;
                                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                                    'blk_7: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 6i64;
                                                        } else {
                                                            s_i64_0 = l2;
                                                            s_i64_1 = 68719476735i64;
                                                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                                            'blk_8: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = 7i64;
                                                                } else {
                                                                    s_i32_0 = l0;
                                                                    vm.enter_call()?;
                                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                                    vm.exit_call();
                                                                    let __t0 = __call_res?;
                                                                    s_i32_0 = __t0;
                                                                    vm.enter_call()?;
                                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                                                                    vm.exit_call();
                                                                    let __t1 = __call_res?;
                                                                    s_i32_0 = __t1;
                                                                    l4 = s_i32_0;
                                                                    s_i32_0 = 128i32;
                                                                    s_i32_1 = l4;
                                                                    vm.enter_call()?;
                                                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                                    vm.exit_call();
                                                                    let __t2 = __call_res?;
                                                                    s_i32_0 = __t2;
                                                                    l5 = s_i32_0;
                                                                    s_i32_0 = l5;
                                                                    s_i32_1 = 38i32;
                                                                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                                                                    'blk_9: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 0i32;
                                                                        } else {
                                                                            s_i32_0 = l5;
                                                                            s_i32_1 = 38i32;
                                                                            vm.enter_call()?;
                                                                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                                            vm.exit_call();
                                                                            let __t3 = __call_res?;
                                                                            s_i32_0 = __t3;
                                                                            s_i32_1 = 5i32;
                                                                            vm.enter_call()?;
                                                                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                                                                            vm.exit_call();
                                                                            let __t4 = __call_res?;
                                                                            s_i32_0 = __t4;
                                                                            s_i32_1 = 6i32;
                                                                            s_i32_0 = ops::i32_div_u(s_i32_0, s_i32_1)?;
                                                                        }
                                                                    }
                                                                    l6 = s_i32_0;
                                                                    s_i64_0 = 8i64;
                                                                    s_i32_1 = l6;
                                                                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                                                                    vm.enter_call()?;
                                                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                                                                    vm.exit_call();
                                                                    let __t5 = __call_res?;
                                                                    s_i64_0 = __t5;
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
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l7 = s_i32_0;
            s_i32_0 = 128i32;
            s_i32_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = 38i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = l8;
                    s_i32_1 = 38i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    s_i32_1 = 5i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    s_i32_1 = 6i32;
                    s_i32_0 = ops::i32_div_u(s_i32_0, s_i32_1)?;
                }
            }
            l9 = s_i32_0;
            s_i64_0 = 8i64;
            s_i32_1 = l9;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i64_0 = __t11;
        }
    }
    l10 = s_i64_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i64_0 = l10;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_363e83a8dfd0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = l4;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l3;
            s_i64_1 = 127i64;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_1 = __t0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            return Ok(());
        } else {
        }
    }
    s_i64_0 = l4;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = l3;
            s_i64_1 = 68719476735i64;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l5 = s_i32_0;
            s_i32_0 = 192i32;
            l6 = s_i32_0;
            s_i64_0 = l3;
            s_i64_1 = 2047i64;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            'blk_5: {
                if s_i32_0 != 0 {
                } else {
                    s_i64_0 = l3;
                    s_i64_1 = 65535i64;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 2i32;
                            l5 = s_i32_0;
                            s_i32_0 = 224i32;
                            l6 = s_i32_0;
                        } else {
                            s_i64_0 = l3;
                            s_i64_1 = 2097151i64;
                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 3i32;
                                    l5 = s_i32_0;
                                    s_i32_0 = 240i32;
                                    l6 = s_i32_0;
                                } else {
                                    s_i64_0 = l3;
                                    s_i64_1 = 67108863i64;
                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 4i32;
                                            l5 = s_i32_0;
                                            s_i32_0 = 248i32;
                                            l6 = s_i32_0;
                                        } else {
                                            s_i64_0 = l3;
                                            s_i64_1 = 2147483647i64;
                                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 5i32;
                                                    l5 = s_i32_0;
                                                    s_i32_0 = 252i32;
                                                    l6 = s_i32_0;
                                                } else {
                                                    s_i32_0 = 6i32;
                                                    l5 = s_i32_0;
                                                    s_i32_0 = 254i32;
                                                    l6 = s_i32_0;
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
            s_i32_0 = l5;
            s_i32_1 = 6i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l7 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l6;
            s_i64_2 = l3;
            s_i32_3 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_2 = __t2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_2, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_2 = __t3;
            s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
            s_i32_2 = 255i32;
            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l8;
                    s_i32_1 = l5;
                    s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = l5;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    s_i32_1 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    s_i32_1 = 6i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                    l9 = s_i32_0;
                    s_i32_0 = l0;
                    s_i32_1 = 128i32;
                    s_i64_2 = l3;
                    s_i32_3 = l9;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i64_2 = __t7;
                    s_i64_3 = 63i64;
                    s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_2, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_2 = __t8;
                    s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l8;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l8 = s_i32_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l10 = s_i32_0;
    s_i32_0 = l10;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_0 = __t11;
    l11 = s_i32_0;
    s_i32_0 = 128i32;
    s_i32_1 = l11;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l12 = s_i32_0;
    s_i32_0 = l12;
    s_i32_1 = 38i32;
    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = l12;
            s_i32_1 = 38i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
            s_i32_1 = 5i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            s_i32_1 = 6i32;
            s_i32_0 = ops::i32_div_u(s_i32_0, s_i32_1)?;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_1 = 6i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    l14 = s_i32_0;
    s_i32_0 = l14;
    s_i32_1 = 6i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_0 = __t16;
    l15 = s_i32_0;
    s_i32_0 = l15;
    s_i32_1 = 128i32;
    s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = l10;
            s_i32_1 = l15;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i64_1 = 3i64;
            s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 255i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = 128i32;
    s_i32_2 = l13;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_2, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i32_2 = __t19;
    s_i32_3 = 2i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_2 = __t20;
    s_i32_3 = l16;
    s_i32_2 = ops::i32_or(s_i32_2, s_i32_3);
    s_i32_3 = 255i32;
    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
    s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
    s_i32_2 = 255i32;
    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = 0i32;
    l17 = s_i32_0;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l17;
            s_i32_1 = l14;
            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_14;
            }
            s_i32_0 = l14;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_0 = __t21;
            s_i32_1 = l17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_0 = __t22;
            s_i32_1 = 6i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            l18 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l18;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            l19 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = 128i32;
            s_i32_2 = l19;
            s_i64_2 = ops::i64_load(vm, 0, s_i32_2, 0u32)?;
            s_i64_3 = 63i64;
            s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_2, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_2 = __t25;
            s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
            s_i32_2 = 255i32;
            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l17;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            l17 = s_i32_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    return Ok(());
    }

    pub fn f_1584c609c106(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_d2edcef27d6f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 4i64;
    s_i64_0 = ops::i64_mul(s_i64_0, s_i64_1);
    s_i64_1 = 64i64;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = 0i32;
    l6 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l4;
            s_i32_1 = l6;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = l7;
                s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                l8 = s_i64_0;
                s_i32_0 = l7;
                s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                l9 = s_i64_0;
                s_i64_0 = l9;
                s_i64_1 = 0i64;
                s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i64_0 = l8;
                        s_i64_1 = 127i64;
                        s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l2;
                                s_i64_1 = l8;
                                vm.enter_call()?;
                                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_1, host);
                                vm.exit_call();
                                let __t1 = __call_res?;
                                s_i32_1 = __t1;
                                vm.enter_call()?;
                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                vm.exit_call();
                                __call_res?;
                            } else {
                                s_i64_0 = l8;
                                s_i64_1 = 65536i64;
                                s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                                'blk_6: {
                                    if s_i32_0 != 0 {
                                        s_i64_0 = l8;
                                        s_i64_1 = 2097151i64;
                                        s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_7: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = l2;
                                        s_i32_1 = 240i32;
                                        s_i64_2 = l8;
                                        s_i32_3 = 18i32;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                        vm.exit_call();
                                        let __t2 = __call_res?;
                                        s_i64_2 = __t2;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                        vm.exit_call();
                                        let __t3 = __call_res?;
                                        s_i32_2 = __t3;
                                        s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                        s_i32_2 = 255i32;
                                        s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                        vm.exit_call();
                                        __call_res?;
                                        s_i32_0 = l2;
                                        s_i32_1 = 128i32;
                                        s_i64_2 = l8;
                                        s_i32_3 = 12i32;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                        vm.exit_call();
                                        let __t4 = __call_res?;
                                        s_i64_2 = __t4;
                                        s_i64_3 = 63i64;
                                        s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                        vm.exit_call();
                                        let __t5 = __call_res?;
                                        s_i32_2 = __t5;
                                        s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                        s_i32_2 = 255i32;
                                        s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                        vm.exit_call();
                                        __call_res?;
                                        s_i32_0 = l2;
                                        s_i32_1 = 128i32;
                                        s_i64_2 = l8;
                                        s_i32_3 = 6i32;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                        vm.exit_call();
                                        let __t6 = __call_res?;
                                        s_i64_2 = __t6;
                                        s_i64_3 = 63i64;
                                        s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                        vm.exit_call();
                                        let __t7 = __call_res?;
                                        s_i32_2 = __t7;
                                        s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                        s_i32_2 = 255i32;
                                        s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                        vm.exit_call();
                                        __call_res?;
                                        s_i32_0 = l2;
                                        s_i32_1 = 128i32;
                                        s_i64_2 = l8;
                                        s_i64_3 = 63i64;
                                        s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                        vm.exit_call();
                                        let __t8 = __call_res?;
                                        s_i32_2 = __t8;
                                        s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                        s_i32_2 = 255i32;
                                        s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                        vm.exit_call();
                                        __call_res?;
                                    } else {
                                        s_i64_0 = l8;
                                        s_i64_1 = 2097152i64;
                                        s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                                        'blk_8: {
                                            if s_i32_0 != 0 {
                                                s_i64_0 = l8;
                                                s_i64_1 = 67108863i64;
                                                s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = l2;
                                                s_i32_1 = 248i32;
                                                s_i64_2 = l8;
                                                s_i32_3 = 24i32;
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                                vm.exit_call();
                                                let __t9 = __call_res?;
                                                s_i64_2 = __t9;
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                                vm.exit_call();
                                                let __t10 = __call_res?;
                                                s_i32_2 = __t10;
                                                s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                                s_i32_2 = 255i32;
                                                s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                vm.exit_call();
                                                __call_res?;
                                                s_i32_0 = l2;
                                                s_i32_1 = 128i32;
                                                s_i64_2 = l8;
                                                s_i32_3 = 18i32;
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                                vm.exit_call();
                                                let __t11 = __call_res?;
                                                s_i64_2 = __t11;
                                                s_i64_3 = 63i64;
                                                s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                                vm.exit_call();
                                                let __t12 = __call_res?;
                                                s_i32_2 = __t12;
                                                s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                                s_i32_2 = 255i32;
                                                s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                vm.exit_call();
                                                __call_res?;
                                                s_i32_0 = l2;
                                                s_i32_1 = 128i32;
                                                s_i64_2 = l8;
                                                s_i32_3 = 12i32;
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                                vm.exit_call();
                                                let __t13 = __call_res?;
                                                s_i64_2 = __t13;
                                                s_i64_3 = 63i64;
                                                s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                                vm.exit_call();
                                                let __t14 = __call_res?;
                                                s_i32_2 = __t14;
                                                s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                                s_i32_2 = 255i32;
                                                s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                vm.exit_call();
                                                __call_res?;
                                                s_i32_0 = l2;
                                                s_i32_1 = 128i32;
                                                s_i64_2 = l8;
                                                s_i32_3 = 6i32;
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, s_i64_2, s_i32_3, host);
                                                vm.exit_call();
                                                let __t15 = __call_res?;
                                                s_i64_2 = __t15;
                                                s_i64_3 = 63i64;
                                                s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                                vm.exit_call();
                                                let __t16 = __call_res?;
                                                s_i32_2 = __t16;
                                                s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                                s_i32_2 = 255i32;
                                                s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                vm.exit_call();
                                                __call_res?;
                                                s_i32_0 = l2;
                                                s_i32_1 = 128i32;
                                                s_i64_2 = l8;
                                                s_i64_3 = 63i64;
                                                s_i64_2 = ops::i64_and(s_i64_2, s_i64_3);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host);
                                                vm.exit_call();
                                                let __t17 = __call_res?;
                                                s_i32_2 = __t17;
                                                s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                                                s_i32_2 = 255i32;
                                                s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                                vm.exit_call();
                                                __call_res?;
                                            } else {
                                                s_i32_0 = l2;
                                                s_i32_1 = l7;
                                                vm.enter_call()?;
                                                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                                vm.exit_call();
                                                __call_res?;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        s_i32_0 = l2;
                        s_i32_1 = l7;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                    }
                }
            }
            s_i32_0 = l6;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l6 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_371451ca8a73(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i64_0 = l1;
            l6 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i64_1 = l6;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l8;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l9 = s_i32_0;
    s_i32_0 = l9;
    s_i32_1 = 128i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l10 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l11 = s_i32_0;
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i64_0 = __t5;
            l12 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l13 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = l10;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i64_1 = l12;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l13;
            l14 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l14;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l9;
    s_i32_1 = 194i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l15 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            l16 = s_i32_0;
            s_i64_0 = l1;
            l17 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l18 = s_i32_0;
            s_i32_0 = l18;
            s_i32_1 = l15;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l16;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i64_1 = l17;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l18;
            l19 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l19;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l9;
    s_i32_1 = 255i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i64_0 = __t11;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l20 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    l21 = s_i32_0;
                    s_i64_0 = l1;
                    l22 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l23 = s_i32_0;
                    s_i32_0 = l23;
                    s_i32_1 = l20;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l23;
                    s_i32_1 = l21;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l23;
                    s_i64_1 = l22;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l23;
                    l24 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l24;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l1;
            s_i64_2 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i64_1 = __t14;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_0 = __t15;
            l25 = s_i32_0;
            s_i32_0 = l25;
            s_i32_1 = 192i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 128i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_0 = __t16;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l26 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l27 = s_i32_0;
                    s_i64_0 = l1;
                    l28 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
                    l29 = s_i32_0;
                    s_i32_0 = l29;
                    s_i32_1 = l26;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = l27;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i64_1 = l28;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l29;
                    l30 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l30;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l25;
            s_i32_1 = 2i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            s_i32_1 = 15i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            l31 = s_i32_0;
            s_i64_0 = 8i64;
            s_i32_1 = l31;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i64_0 = __t20;
            l32 = s_i64_0;
            s_i64_0 = l1;
            s_i64_1 = l32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i64_0 = __t21;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l33 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    l34 = s_i32_0;
                    s_i64_0 = l1;
                    l35 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l36 = s_i32_0;
                    s_i32_0 = l36;
                    s_i32_1 = l33;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i32_1 = l34;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i64_1 = l35;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l36;
                    l37 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l37;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l25;
            s_i32_1 = 3i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            l38 = s_i32_0;
            s_i64_0 = 2i64;
            l39 = s_i64_0;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l39;
                    s_i64_1 = l32;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l1;
                    s_i64_2 = l39;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t25 = __call_res?;
                    s_i64_1 = __t25;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l40 = s_i32_0;
                    s_i32_0 = l40;
                    s_i32_1 = 192i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 128i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_0 = __t27;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l41 = s_i32_0;
                            s_i64_0 = 0i64;
                            s_i64_1 = 0i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t28 = __call_res?;
                            s_i32_0 = __t28;
                            l42 = s_i32_0;
                            s_i64_0 = l1;
                            l43 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t29 = __call_res?;
                            s_i32_0 = __t29;
                            l44 = s_i32_0;
                            s_i32_0 = l44;
                            s_i32_1 = l41;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l44;
                            s_i32_1 = l42;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l44;
                            s_i64_1 = l43;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l44;
                            l45 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l45;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l38;
                    s_i32_1 = 6i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t30 = __call_res?;
                    s_i32_0 = __t30;
                    s_i32_1 = l40;
                    s_i32_2 = 63i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_1, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_1 = __t31;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                    l38 = s_i32_0;
                    s_i64_0 = l39;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i64_0 = __t33;
                    l39 = s_i64_0;
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = l31;
            s_i32_1 = 0i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 36i32;
                } else {
                    s_i32_0 = 32i32;
                    s_i32_1 = 6i32;
                    s_i32_2 = l31;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_1 = __t34;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                }
            }
            l46 = s_i32_0;
            s_i64_0 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            s_i32_1 = l46;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_0 = __t37;
            vm.deduct_1(host)?;
            l47 = s_i32_0;
            s_i32_0 = l38;
            s_i32_1 = l47;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_0 = __t38;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l48 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t39 = __call_res?;
                    s_i32_0 = __t39;
                    l49 = s_i32_0;
                    s_i64_0 = l1;
                    l50 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t40 = __call_res?;
                    s_i32_0 = __t40;
                    l51 = s_i32_0;
                    s_i32_0 = l51;
                    s_i32_1 = l48;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l51;
                    s_i32_1 = l49;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l51;
                    s_i64_1 = l50;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l51;
                    l52 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l52;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = 1i32;
            l53 = s_i32_0;
            s_i32_0 = l38;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host);
            vm.exit_call();
            let __t41 = __call_res?;
            s_i32_0 = __t41;
            l54 = s_i32_0;
            s_i64_0 = l1;
            s_i64_1 = l32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t42 = __call_res?;
            s_i64_0 = __t42;
            l55 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t43 = __call_res?;
            s_i32_0 = __t43;
            l56 = s_i32_0;
            s_i32_0 = l56;
            s_i32_1 = l53;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l56;
            s_i32_1 = l54;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l56;
            s_i64_1 = l55;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l56;
            l57 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l57;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = 7i64;
    l58 = s_i64_0;
    s_i64_0 = 2147483648i64;
    l59 = s_i64_0;
    s_i32_0 = 0i32;
    l60 = s_i32_0;
    s_i32_0 = l9;
    s_i32_1 = 224i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i32_1 = 255i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i32_1 = 192i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t44 = __call_res?;
    s_i32_0 = __t44;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i64_0 = 2i64;
            l58 = s_i64_0;
            s_i64_0 = 128i64;
            l59 = s_i64_0;
            s_i32_0 = 31i32;
            l60 = s_i32_0;
        } else {
            s_i32_0 = l9;
            s_i32_1 = 240i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 224i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t45 = __call_res?;
            s_i32_0 = __t45;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i64_0 = 3i64;
                    l58 = s_i64_0;
                    s_i64_0 = 2048i64;
                    l59 = s_i64_0;
                    s_i32_0 = 15i32;
                    l60 = s_i32_0;
                } else {
                    s_i32_0 = l9;
                    s_i32_1 = 248i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 240i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_0 = __t46;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 4i64;
                            l58 = s_i64_0;
                            s_i64_0 = 65536i64;
                            l59 = s_i64_0;
                            s_i32_0 = 7i32;
                            l60 = s_i32_0;
                        } else {
                            s_i32_0 = l9;
                            s_i32_1 = 252i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 248i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t47 = __call_res?;
                            s_i32_0 = __t47;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 5i64;
                                    l58 = s_i64_0;
                                    s_i64_0 = 2097152i64;
                                    l59 = s_i64_0;
                                    s_i32_0 = 3i32;
                                    l60 = s_i32_0;
                                } else {
                                    s_i32_0 = l9;
                                    s_i32_1 = 254i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    s_i32_1 = 252i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t48 = __call_res?;
                                    s_i32_0 = __t48;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 6i64;
                                            l58 = s_i64_0;
                                            s_i64_0 = 67108864i64;
                                            l59 = s_i64_0;
                                            s_i32_0 = 1i32;
                                            l60 = s_i32_0;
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
    s_i64_0 = l1;
    s_i64_1 = l58;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t49 = __call_res?;
    s_i64_0 = __t49;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l61 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            l62 = s_i32_0;
            s_i64_0 = l1;
            l63 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            l64 = s_i32_0;
            s_i32_0 = l64;
            s_i32_1 = l61;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l64;
            s_i32_1 = l62;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l64;
            s_i64_1 = l63;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l64;
            l65 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l65;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l9;
    s_i32_1 = l60;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i32_1 = 255i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i32_1 = 255i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l66 = s_i64_0;
    s_i64_0 = 1i64;
    l67 = s_i64_0;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l67;
            s_i64_1 = l58;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_19;
            }
            s_i32_0 = l0;
            s_i64_1 = l1;
            s_i64_2 = l67;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i64_1 = __t52;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t53 = __call_res?;
            s_i32_0 = __t53;
            l68 = s_i32_0;
            s_i32_0 = l68;
            s_i32_1 = 192i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            s_i32_1 = 128i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t54 = __call_res?;
            s_i32_0 = __t54;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l69 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t55 = __call_res?;
                    s_i32_0 = __t55;
                    l70 = s_i32_0;
                    s_i64_0 = l1;
                    l71 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t56 = __call_res?;
                    s_i32_0 = __t56;
                    l72 = s_i32_0;
                    s_i32_0 = l72;
                    s_i32_1 = l69;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l72;
                    s_i32_1 = l70;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l72;
                    s_i64_1 = l71;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l72;
                    l73 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l73;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i64_0 = l66;
            s_i32_1 = 6i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, s_i64_0, s_i32_1, host);
            vm.exit_call();
            let __t57 = __call_res?;
            s_i64_0 = __t57;
            s_i32_1 = l68;
            s_i32_2 = 63i32;
            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
            s_i32_2 = 255i32;
            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
            s_i32_2 = 255i32;
            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i64_0 = ops::i64_or(s_i64_0, s_i64_1);
            l66 = s_i64_0;
            s_i64_0 = l67;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t58 = __call_res?;
            s_i64_0 = __t58;
            l67 = s_i64_0;
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i64_0 = l66;
    s_i64_1 = l59;
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l74 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t59 = __call_res?;
            s_i32_0 = __t59;
            l75 = s_i32_0;
            s_i64_0 = l1;
            l76 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t60 = __call_res?;
            s_i32_0 = __t60;
            l77 = s_i32_0;
            s_i32_0 = l77;
            s_i32_1 = l74;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l77;
            s_i32_1 = l75;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l77;
            s_i64_1 = l76;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l77;
            l78 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l78;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 1i32;
    l79 = s_i32_0;
    s_i64_0 = l66;
    s_i64_1 = 0i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t61 = __call_res?;
    s_i32_0 = __t61;
    l80 = s_i32_0;
    s_i64_0 = l1;
    s_i64_1 = l58;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t62 = __call_res?;
    s_i64_0 = __t62;
    l81 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t63 = __call_res?;
    s_i32_0 = __t63;
    l82 = s_i32_0;
    s_i32_0 = l82;
    s_i32_1 = l79;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l82;
    s_i32_1 = l80;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l82;
    vm.deduct_1(host)?;
    s_i64_1 = l81;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l82;
    l83 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l83;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_e6de5bc790a7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    let mut l22: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i32_1 = 2i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, s_i64_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = 128i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l3;
                    s_i32_1 = l5;
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    l6 = s_i64_1;
                    s_i64_1 = 0i64;
                    l7 = s_i64_1;
                    s_i32_1 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_1 = __t4;
                    l8 = s_i32_1;
                    s_i32_1 = l8;
                    s_i64_2 = l6;
                    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                    s_i32_1 = l8;
                    s_i64_2 = l7;
                    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                    s_i32_1 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l4;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l5;
            s_i32_1 = 240i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    s_i32_1 = 247i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_0 = l4;
                    s_i64_1 = 4i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l9 = s_i64_0;
                    s_i64_0 = l9;
                    s_i64_1 = l2;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l10 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l11 = s_i32_0;
                            s_i32_0 = l11;
                            s_i32_1 = l11;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l11;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l11;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l11;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l11;
                            l12 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            l13 = s_i32_0;
                            s_i32_0 = l13;
                            s_i32_1 = l10;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l13;
                            s_i32_1 = l12;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l13;
                            l14 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l14;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 1i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l15 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 2i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    l16 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 3i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_0 = __t11;
                    l17 = s_i32_0;
                    s_i32_0 = l15;
                    s_i32_1 = 192i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 128i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l16;
                            s_i32_1 = 192i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 128i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t13 = __call_res?;
                            s_i32_0 = __t13;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l17;
                                    s_i32_1 = 192i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    s_i32_1 = 128i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t14 = __call_res?;
                                    s_i32_0 = __t14;
                                }
                            }
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l18 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i32_0 = __t15;
                            l19 = s_i32_0;
                            s_i32_0 = l19;
                            s_i32_1 = l19;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l19;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l19;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l19;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l19;
                            l20 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t16 = __call_res?;
                            s_i32_0 = __t16;
                            l21 = s_i32_0;
                            s_i32_0 = l21;
                            s_i32_1 = l18;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l21;
                            s_i32_1 = l20;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l21;
                            l22 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l22;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l5;
                    s_i32_1 = 7i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_1 = 18i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_0, s_i32_1, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i64_0 = __t17;
                    s_i32_1 = l15;
                    s_i32_2 = 63i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_2 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i64_1 = __t18;
                    s_i32_2 = l16;
                    s_i32_3 = 63i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i64_2 = ops::i64_extend_i32_u(s_i32_2);
                    s_i32_3 = 6i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_2, s_i32_3, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i64_2 = __t19;
                    s_i32_3 = l17;
                    s_i32_4 = 63i32;
                    s_i32_3 = ops::i32_and(s_i32_3, s_i32_4);
                    s_i32_4 = 255i32;
                    s_i32_3 = ops::i32_and(s_i32_3, s_i32_4);
                    s_i32_4 = 255i32;
                    s_i32_3 = ops::i32_and(s_i32_3, s_i32_4);
                    s_i64_3 = ops::i64_extend_i32_u(s_i32_3);
                    s_i64_2 = ops::i64_or(s_i64_2, s_i64_3);
                    s_i64_1 = ops::i64_or(s_i64_1, s_i64_2);
                    s_i64_0 = ops::i64_or(s_i64_0, s_i64_1);
                    l23 = s_i64_0;
                    s_i64_0 = l23;
                    s_i64_1 = 65536i64;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l24 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t20 = __call_res?;
                            s_i32_0 = __t20;
                            l25 = s_i32_0;
                            s_i32_0 = l25;
                            s_i32_1 = l25;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l25;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l25;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l25;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l25;
                            l26 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t21 = __call_res?;
                            s_i32_0 = __t21;
                            l27 = s_i32_0;
                            s_i32_0 = l27;
                            s_i32_1 = l24;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l27;
                            s_i32_1 = l26;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l27;
                            l28 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l28;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l3;
                    s_i64_1 = l23;
                    l29 = s_i64_1;
                    s_i64_1 = 0i64;
                    l30 = s_i64_1;
                    s_i32_1 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_1 = __t22;
                    vm.deduct_1(host)?;
                    l31 = s_i32_1;
                    s_i32_1 = l31;
                    s_i64_2 = l29;
                    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                    s_i32_1 = l31;
                    s_i64_2 = l30;
                    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                    s_i32_1 = l31;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l5;
            s_i32_1 = 248i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    s_i32_1 = 251i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_0 = __t24;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = l4;
                    s_i64_1 = 5i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l32 = s_i64_0;
                    s_i64_0 = l32;
                    s_i64_1 = l2;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l33 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t25 = __call_res?;
                            s_i32_0 = __t25;
                            l34 = s_i32_0;
                            s_i32_0 = l34;
                            s_i32_1 = l34;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l34;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l34;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l34;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l34;
                            l35 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t26 = __call_res?;
                            s_i32_0 = __t26;
                            l36 = s_i32_0;
                            s_i32_0 = l36;
                            s_i32_1 = l33;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l36;
                            s_i32_1 = l35;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l36;
                            l37 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l37;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 1i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_0 = __t27;
                    l38 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 2i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t28 = __call_res?;
                    s_i32_0 = __t28;
                    l39 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 3i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t29 = __call_res?;
                    s_i32_0 = __t29;
                    l40 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 4i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t30 = __call_res?;
                    s_i32_0 = __t30;
                    l41 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_1 = 192i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 128i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l39;
                            s_i32_1 = 192i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 128i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t32 = __call_res?;
                            s_i32_0 = __t32;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l40;
                                    s_i32_1 = 192i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    s_i32_1 = 128i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t33 = __call_res?;
                                    s_i32_0 = __t33;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = l41;
                                            s_i32_1 = 192i32;
                                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                            s_i32_1 = 255i32;
                                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                            s_i32_1 = 128i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                                            vm.exit_call();
                                            let __t34 = __call_res?;
                                            s_i32_0 = __t34;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l42 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t35 = __call_res?;
                            s_i32_0 = __t35;
                            l43 = s_i32_0;
                            s_i32_0 = l43;
                            s_i32_1 = l43;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l43;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l43;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l43;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l43;
                            l44 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t36 = __call_res?;
                            s_i32_0 = __t36;
                            l45 = s_i32_0;
                            s_i32_0 = l45;
                            s_i32_1 = l42;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l45;
                            s_i32_1 = l44;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l45;
                            l46 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l46;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l5;
                    s_i32_1 = 3i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_1 = 24i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_0, s_i32_1, host);
                    vm.exit_call();
                    let __t37 = __call_res?;
                    s_i64_0 = __t37;
                    s_i32_1 = l38;
                    s_i32_2 = 63i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_2 = 18i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t38 = __call_res?;
                    s_i64_1 = __t38;
                    s_i32_2 = l39;
                    s_i32_3 = 63i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i64_2 = ops::i64_extend_i32_u(s_i32_2);
                    s_i32_3 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_2, s_i32_3, host);
                    vm.exit_call();
                    let __t39 = __call_res?;
                    s_i64_2 = __t39;
                    s_i32_3 = l40;
                    s_i32_4 = 63i32;
                    s_i32_3 = ops::i32_and(s_i32_3, s_i32_4);
                    s_i32_4 = 255i32;
                    s_i32_3 = ops::i32_and(s_i32_3, s_i32_4);
                    s_i32_4 = 255i32;
                    s_i32_3 = ops::i32_and(s_i32_3, s_i32_4);
                    s_i64_3 = ops::i64_extend_i32_u(s_i32_3);
                    s_i32_4 = 6i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, s_i64_3, s_i32_4, host);
                    vm.exit_call();
                    let __t40 = __call_res?;
                    s_i64_3 = __t40;
                    s_i32_4 = l41;
                    s_i32_5 = 63i32;
                    s_i32_4 = ops::i32_and(s_i32_4, s_i32_5);
                    s_i32_5 = 255i32;
                    s_i32_4 = ops::i32_and(s_i32_4, s_i32_5);
                    s_i32_5 = 255i32;
                    s_i32_4 = ops::i32_and(s_i32_4, s_i32_5);
                    s_i64_4 = ops::i64_extend_i32_u(s_i32_4);
                    s_i64_3 = ops::i64_or(s_i64_3, s_i64_4);
                    s_i64_2 = ops::i64_or(s_i64_2, s_i64_3);
                    s_i64_1 = ops::i64_or(s_i64_1, s_i64_2);
                    s_i64_0 = ops::i64_or(s_i64_0, s_i64_1);
                    l47 = s_i64_0;
                    s_i64_0 = l47;
                    s_i64_1 = 2097152i64;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l48 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t41 = __call_res?;
                            s_i32_0 = __t41;
                            l49 = s_i32_0;
                            s_i32_0 = l49;
                            s_i32_1 = l49;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            vm.deduct_1(host)?;
                            s_i32_0 = l49;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l49;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l49;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l49;
                            l50 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t42 = __call_res?;
                            s_i32_0 = __t42;
                            l51 = s_i32_0;
                            s_i32_0 = l51;
                            s_i32_1 = l48;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l51;
                            s_i32_1 = l50;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l51;
                            l52 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l52;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l3;
                    s_i64_1 = l47;
                    l53 = s_i64_1;
                    s_i64_1 = 0i64;
                    l54 = s_i64_1;
                    s_i32_1 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host);
                    vm.exit_call();
                    let __t43 = __call_res?;
                    s_i32_1 = __t43;
                    l55 = s_i32_1;
                    s_i32_1 = l55;
                    s_i64_2 = l53;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                    s_i32_1 = l55;
                    s_i64_2 = l54;
                    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                    s_i32_1 = l55;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l32;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t44 = __call_res?;
            s_i32_0 = __t44;
            l56 = s_i32_0;
            s_i32_0 = l56;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l57 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                    vm.exit_call();
                    let __t45 = __call_res?;
                    s_i32_0 = __t45;
                    l58 = s_i32_0;
                    s_i32_0 = l58;
                    s_i32_1 = l58;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l58;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l58;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l58;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l58;
                    l59 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_0 = __t46;
                    l60 = s_i32_0;
                    s_i32_0 = l60;
                    s_i32_1 = l57;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l60;
                    s_i32_1 = l59;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l60;
                    l61 = s_i32_0;
                    s_i32_0 = l1;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l61;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l3;
            s_i32_1 = l56;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l56;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = 1i32;
    l62 = s_i32_0;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host);
    vm.exit_call();
    let __t47 = __call_res?;
    s_i32_0 = __t47;
    l63 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t48 = __call_res?;
    s_i32_0 = __t48;
    l64 = s_i32_0;
    s_i32_0 = l64;
    s_i32_1 = l62;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l64;
    s_i32_1 = l63;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l64;
    l65 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l65;
    return Ok(s_i32_0);
    }

    pub fn f_04ae7da771bb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = 203i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l2;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l2;
                    s_i32_1 = 616i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l2;
                            s_i32_1 = 2239i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 255i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l3 = s_i32_0;
            s_i32_0 = l0;
            l4 = s_i32_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l5;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 2i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 2i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = l0;
            l6 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l7;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l8;
    return Ok(s_i32_0);
    }

    pub fn f_c0e731f33281(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            l3 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l3;
            let __t0 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, __t0, host);
        } else {
            s_i32_0 = 316i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l4 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l5;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l6;
    return Ok(s_i32_0);
    }

    pub fn f_24bab7d90daf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 2i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = 270i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_1 = __t2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l5 = s_i32_0;
            s_i32_0 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l6;
                    s_i32_1 = 271i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i64_0 = l4;
                            s_i64_1 = 0i64;
                            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l5;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t6 = __call_res?;
                                    s_i32_0 = __t6;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = l6;
                                            s_i32_1 = 262i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
                    s_i32_0 = l3;
                    s_i32_1 = 255i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i32_1 = __t7;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
            s_i32_0 = l3;
            s_i32_1 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l4;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i64_0 = __t8;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 271i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_1 = __t9;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l7 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_6e9ed06f1346(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 5i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = 260i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_1 = __t2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    s_i32_1 = 262i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_1 = __t3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    s_i32_1 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    s_i32_1 = 263i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_1 = __t4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = 0i32;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l5;
            s_i32_1 = l7;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i32_0 = l8;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                vm.exit_call();
                let __t5 = __call_res?;
                s_i32_0 = __t5;
                l9 = s_i32_0;
                s_i32_0 = l9;
                s_i32_1 = 261i32;
                s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = l9;
                        s_i32_1 = 255i32;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = l9;
                                s_i32_1 = 2239i32;
                                s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l3;
                        s_i32_1 = 255i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
                        vm.exit_call();
                        let __t6 = __call_res?;
                        s_i32_1 = __t6;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                    } else {
                    }
                }
                s_i32_0 = l3;
                s_i32_1 = l8;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                __call_res?;
            }
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l7 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 261i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_1 = __t7;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l10 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    pub fn f_43b7049b5c3e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l3 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 6i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l4 = s_i32_0;
            s_i32_0 = l0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = 127i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l6 = s_i32_0;
            s_i32_0 = 7i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l7 = s_i32_0;
            s_i32_0 = 32i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l8;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 4i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 4i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 28u32, s_i32_1)?;
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l9;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = 26i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l10 = s_i32_0;
    s_i32_0 = l10;
    s_i32_1 = 6i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_1 = __t7;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l10;
    s_i32_1 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_1 = __t8;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l10;
            s_i32_1 = 11i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_1 = __t9;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
        } else {
        }
    }
    s_i64_0 = 22i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l11 = s_i32_0;
    s_i32_0 = l2;
    l12 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l12;
            s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l12;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i64_1 = 63i64;
            s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l13 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = 127i32;
            s_i32_2 = l13;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_1 = __t13;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l12;
            s_i32_1 = 6i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            l12 = s_i32_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = l11;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l14 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l14;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i64_0 = l14;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i64_0 = __t15;
            l14 = s_i64_0;
            s_i32_0 = l10;
            s_i32_1 = l11;
            s_i64_2 = l14;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, s_i32_1, s_i64_2, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_1 = __t16;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_1 = __t17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = l10;
    s_i32_1 = 7i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_1 = __t18;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l10;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i32_0 = __t19;
    l15 = s_i32_0;
    s_i32_0 = l3;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l15;
    return Ok(s_i32_0);
    }

    pub fn f_19ba56f7e937(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = 199i32;
    l2 = s_i32_0;
    s_i32_0 = 0i32;
    l3 = s_i32_0;
    s_i64_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l4 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    s_i32_1 = l3;
    s_i32_2 = l4;
    let __t1 = s_i32_0;
    let __t2 = s_i32_1;
    let __t3 = s_i32_2;
    return dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, __t3, host);
    }

    pub fn f_74a8efcad315(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    l3 = s_i32_0;
    s_i32_0 = 0i32;
    l4 = s_i32_0;
    s_i64_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l5 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    s_i32_1 = l4;
    s_i32_2 = l5;
    let __t1 = s_i32_0;
    let __t2 = s_i32_1;
    let __t3 = s_i32_2;
    return dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, __t1, __t2, __t3, host);
    }

    #[inline(never)]
    pub fn f_d64a62e62082(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = 10i64;
    s_i64_1 = l2;
    s_i64_2 = 2i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_1 = __t0;
    s_i64_2 = 3i64;
    s_i64_1 = ops::i64_div_u(s_i64_1, s_i64_2)?;
    s_i64_2 = 4i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i64_1 = __t1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i64_0 = __t2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = 203i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_1 = __t4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    s_i64_1 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_1 = __t5;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = 3i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i64_0 = __t6;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l5 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l4;
            s_i64_2 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i64_1 = __t8;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l6 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l4;
            s_i64_2 = 2i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i64_1 = __t10;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l7 = s_i32_0;
            s_i32_0 = l3;
            s_i32_1 = 127i32;
            s_i32_2 = l5;
            s_i32_3 = 2i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_2 = __t12;
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_1 = __t13;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_1 = __t14;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_1 = 127i32;
            s_i32_2 = l5;
            s_i32_3 = 3i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 4i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_2 = __t15;
            s_i32_3 = l6;
            s_i32_4 = 4i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_3, s_i32_4, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_3 = __t16;
            s_i32_2 = ops::i32_or(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_1 = __t17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_1 = __t18;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_1 = 127i32;
            s_i32_2 = l6;
            s_i32_3 = 15i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 2i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_2 = __t19;
            s_i32_3 = l7;
            s_i32_4 = 6i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_3, s_i32_4, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_3 = __t20;
            s_i32_2 = ops::i32_or(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_1 = __t21;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_1 = __t22;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_1 = 127i32;
            s_i32_2 = l7;
            s_i32_3 = 63i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_1 = __t23;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_1 = __t24;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l4;
            s_i64_1 = 3i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i64_0 = __t25;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = l2;
    s_i64_1 = l4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t26 = __call_res?;
    s_i64_0 = __t26;
    l8 = s_i64_0;
    s_i64_0 = l8;
    s_i64_1 = 1i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            l9 = s_i32_0;
            s_i32_0 = l3;
            s_i32_1 = 127i32;
            s_i32_2 = l9;
            s_i32_3 = 2i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_2 = __t28;
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_1 = __t29;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_1 = __t30;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_1 = 127i32;
            s_i32_2 = l9;
            s_i32_3 = 3i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            s_i32_3 = 4i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_2 = __t31;
            s_i32_3 = 255i32;
            s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t32 = __call_res?;
            s_i32_1 = __t32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t33 = __call_res?;
            s_i32_1 = __t33;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_1 = 195i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t34 = __call_res?;
            s_i32_1 = __t34;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_1 = 195i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i32_1 = __t35;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
        } else {
            s_i64_0 = l8;
            s_i64_1 = 2i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t36 = __call_res?;
                    s_i32_0 = __t36;
                    l10 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    s_i64_2 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t37 = __call_res?;
                    s_i64_1 = __t37;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t38 = __call_res?;
                    s_i32_0 = __t38;
                    l11 = s_i32_0;
                    s_i32_0 = l3;
                    s_i32_1 = 127i32;
                    s_i32_2 = l10;
                    s_i32_3 = 2i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_2, s_i32_3, host);
                    vm.exit_call();
                    let __t39 = __call_res?;
                    s_i32_2 = __t39;
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t40 = __call_res?;
                    s_i32_1 = __t40;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
                    vm.exit_call();
                    let __t41 = __call_res?;
                    s_i32_1 = __t41;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l3;
                    s_i32_1 = 127i32;
                    s_i32_2 = l10;
                    s_i32_3 = 3i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 4i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, s_i32_3, host);
                    vm.exit_call();
                    let __t42 = __call_res?;
                    s_i32_2 = __t42;
                    s_i32_3 = l11;
                    s_i32_4 = 4i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_3, s_i32_4, host);
                    vm.exit_call();
                    let __t43 = __call_res?;
                    s_i32_3 = __t43;
                    s_i32_2 = ops::i32_or(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t44 = __call_res?;
                    s_i32_1 = __t44;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
                    vm.exit_call();
                    let __t45 = __call_res?;
                    s_i32_1 = __t45;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l3;
                    s_i32_1 = 127i32;
                    s_i32_2 = l11;
                    s_i32_3 = 15i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    s_i32_3 = 2i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, s_i32_3, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_2 = __t46;
                    s_i32_3 = 255i32;
                    s_i32_2 = ops::i32_and(s_i32_2, s_i32_3);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t47 = __call_res?;
                    s_i32_1 = __t47;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
                    vm.exit_call();
                    let __t48 = __call_res?;
                    s_i32_1 = __t48;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l3;
                    s_i32_1 = 195i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
                    vm.exit_call();
                    let __t49 = __call_res?;
                    s_i32_1 = __t49;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 204i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host);
    vm.exit_call();
    let __t50 = __call_res?;
    s_i32_1 = __t50;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host);
    vm.exit_call();
    let __t51 = __call_res?;
    s_i32_0 = __t51;
    l12 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l12;
    return Ok(s_i32_0);
    }

    pub fn f_a11a34ded5c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = 246i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l2;
            s_i32_1 = 247i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l2;
                    s_i32_1 = 249i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l2;
                            s_i32_1 = 250i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_2663525a2907(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l1;
            l4 = s_i64_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l4;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l5 = s_i32_0;
    s_i32_0 = l5;
    s_i32_1 = 246i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l5;
            s_i32_1 = 247i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            s_i32_0 = 251i32;
        }
    }
    l6 = s_i32_0;
    s_i64_0 = l1;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i64_0 = __t2;
    l7 = s_i64_0;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l7;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_4;
            }
            s_i32_0 = l0;
            s_i64_1 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_0 = l7;
                    s_i64_1 = 2i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i64_0 = __t5;
                    l7 = s_i64_0;
                } else {
                    s_i32_0 = l8;
                    s_i32_1 = l6;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l7;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i64_0 = __t6;
                            l9 = s_i64_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i64_0 = l9;
                            return Ok(s_i64_0);
                        } else {
                            s_i64_0 = l7;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i64_0 = __t7;
                            l7 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i64_0 = l3;
    l10 = s_i64_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i64_0 = l10;
    return Ok(s_i64_0);
    }

    pub fn f_7adc4ccad0b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t0 = __call_res?;
                    s_i32_0 = __t0;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t1 = __call_res?;
                    s_i32_0 = __t1;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_0 = __t2;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = l4;
    l5 = s_i64_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i64_0 = l5;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_0eac6dccc82b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i64_0 = l1;
            l6 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i64_1 = l6;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l8;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l9 = s_i32_0;
    s_i32_0 = l9;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l10 = s_i32_0;
    s_i32_0 = l10;
    s_i32_1 = 2239i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i64_0 = __t4;
            l11 = s_i64_0;
            s_i64_0 = l11;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l12 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    l13 = s_i32_0;
                    s_i64_0 = l1;
                    l14 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                    s_i32_1 = l12;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l15;
                    s_i32_1 = l13;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l15;
                    s_i64_1 = l14;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l15;
                    l16 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l16;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l11;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l17 = s_i32_0;
            s_i32_0 = l17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = l1;
                    s_i64_1 = 2i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i64_0 = __t9;
                    s_i64_1 = l3;
                    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l18 = s_i32_0;
                            s_i64_0 = 0i64;
                            s_i64_1 = 0i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                            l19 = s_i32_0;
                            s_i64_0 = l1;
                            l20 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            l21 = s_i32_0;
                            s_i32_0 = l21;
                            s_i32_1 = l18;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l21;
                            s_i32_1 = l19;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l21;
                            s_i64_1 = l20;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l21;
                            l22 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l22;
                            return Ok(s_i32_0);
                        } else {
                            s_i32_0 = 1i32;
                            l23 = s_i32_0;
                            s_i32_0 = l0;
                            s_i64_1 = l1;
                            s_i64_2 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i64_1 = __t12;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t13 = __call_res?;
                            s_i32_0 = __t13;
                            l24 = s_i32_0;
                            s_i64_0 = l1;
                            s_i64_1 = 3i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t14 = __call_res?;
                            s_i64_0 = __t14;
                            l25 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i32_0 = __t15;
                            l26 = s_i32_0;
                            s_i32_0 = l26;
                            s_i32_1 = l23;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l26;
                            s_i32_1 = l24;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l26;
                            s_i64_1 = l25;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l26;
                            l27 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l27;
                            return Ok(s_i32_0);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                    s_i32_0 = 1i32;
                    l28 = s_i32_0;
                    s_i32_0 = l17;
                    l29 = s_i32_0;
                    s_i64_0 = l1;
                    s_i64_1 = 2i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i64_0 = __t16;
                    l30 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l31 = s_i32_0;
                    s_i32_0 = l31;
                    s_i32_1 = l28;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l31;
                    s_i32_1 = l29;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l31;
                    s_i64_1 = l30;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l31;
                    l32 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l32;
                    return Ok(s_i32_0);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = l10;
    s_i32_1 = 255i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i64_0 = __t18;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l33 = s_i32_0;
                    s_i64_0 = 0i64;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    l34 = s_i32_0;
                    s_i64_0 = l1;
                    l35 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l36 = s_i32_0;
                    s_i32_0 = l36;
                    s_i32_1 = l33;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i32_1 = l34;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i64_1 = l35;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l36;
                } else {
                    s_i32_0 = 1i32;
                    l37 = s_i32_0;
                    s_i32_0 = l0;
                    s_i64_1 = l1;
                    s_i64_2 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i64_1 = __t21;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    l38 = s_i32_0;
                    s_i64_0 = l1;
                    s_i64_1 = 2i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i64_0 = __t23;
                    l39 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_0 = __t24;
                    l40 = s_i32_0;
                    s_i32_0 = l40;
                    s_i32_1 = l37;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = l38;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i64_1 = l39;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l40;
                }
            }
        } else {
            s_i32_0 = 1i32;
            l41 = s_i32_0;
            s_i32_0 = l9;
            l42 = s_i32_0;
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i64_0 = __t25;
            l43 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            l44 = s_i32_0;
            s_i32_0 = l44;
            s_i32_1 = l41;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l44;
            s_i32_1 = l42;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l44;
            s_i64_1 = l43;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l44;
        }
    }
    l45 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l45;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_2c93fc822804(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i64_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i32_1 = 270i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l5;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i64_0 = l1;
            l7 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i64_1 = l7;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l9;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = 16i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l10 = s_i32_0;
    s_i64_0 = l1;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i64_0 = __t5;
    l11 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l11;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l0;
            s_i64_1 = l11;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l12 = s_i32_0;
            s_i32_0 = l12;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l13 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = 271i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l14 = s_i32_0;
                    s_i32_0 = l10;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_0 = __t8;
                    l15 = s_i32_0;
                    s_i64_0 = l11;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i64_0 = __t9;
                    l16 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    l17 = s_i32_0;
                    s_i32_0 = l17;
                    s_i32_1 = l14;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l17;
                    s_i32_1 = l15;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l17;
                    s_i64_1 = l16;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l17;
                    l18 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l18;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l12;
            l19 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = 2239i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_0 = l11;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i64_0 = __t11;
                    s_i64_1 = l3;
                    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l20 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i32_0 = __t12;
                            l21 = s_i32_0;
                            s_i32_0 = l21;
                            s_i32_1 = l21;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l21;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l21;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l21;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l21;
                            l22 = s_i32_0;
                            s_i64_0 = l1;
                            l23 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t13 = __call_res?;
                            s_i32_0 = __t13;
                            l24 = s_i32_0;
                            s_i32_0 = l24;
                            s_i32_1 = l20;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l24;
                            s_i32_1 = l22;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l24;
                            s_i64_1 = l23;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l24;
                            l25 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l25;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l11;
                    s_i64_2 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i64_1 = __t14;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_0 = __t15;
                    l19 = s_i32_0;
                    s_i32_0 = l19;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l11;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t17 = __call_res?;
                            s_i64_0 = __t17;
                            s_i64_1 = l3;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l26 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t18 = __call_res?;
                                    s_i32_0 = __t18;
                                    l27 = s_i32_0;
                                    s_i32_0 = l27;
                                    s_i32_1 = l27;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l27;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l27;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l27;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l27;
                                    l28 = s_i32_0;
                                    s_i64_0 = l1;
                                    l29 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t19 = __call_res?;
                                    s_i32_0 = __t19;
                                    l30 = s_i32_0;
                                    s_i32_0 = l30;
                                    s_i32_1 = l26;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l30;
                                    s_i32_1 = l28;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l30;
                                    s_i64_1 = l29;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l30;
                                    l31 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l31;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l0;
                            s_i64_1 = l11;
                            s_i64_2 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t20 = __call_res?;
                            s_i64_1 = __t20;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t21 = __call_res?;
                            s_i32_0 = __t21;
                            l19 = s_i32_0;
                            s_i64_0 = l11;
                            s_i64_1 = 3i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i64_0 = __t22;
                            l11 = s_i64_0;
                        } else {
                            s_i64_0 = l11;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t23 = __call_res?;
                            s_i64_0 = __t23;
                            l11 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_0 = l13;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l11;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t24 = __call_res?;
                            s_i64_0 = __t24;
                            s_i64_1 = l3;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l32 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t25 = __call_res?;
                                    s_i32_0 = __t25;
                                    l33 = s_i32_0;
                                    s_i32_0 = l33;
                                    s_i32_1 = l33;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l33;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l33;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l33;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l33;
                                    l34 = s_i32_0;
                                    s_i64_0 = l1;
                                    l35 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t26 = __call_res?;
                                    s_i32_0 = __t26;
                                    l36 = s_i32_0;
                                    s_i32_0 = l36;
                                    s_i32_1 = l32;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l36;
                                    s_i32_1 = l34;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l36;
                                    s_i64_1 = l35;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l36;
                                    l37 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l37;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l0;
                            s_i64_1 = l11;
                            s_i64_2 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t27 = __call_res?;
                            s_i64_1 = __t27;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t28 = __call_res?;
                            s_i32_0 = __t28;
                            l19 = s_i32_0;
                            s_i64_0 = l11;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t29 = __call_res?;
                            s_i64_0 = __t29;
                            l11 = s_i64_0;
                        } else {
                            s_i64_0 = l11;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t30 = __call_res?;
                            s_i64_0 = __t30;
                            l11 = s_i64_0;
                        }
                    }
                }
            }
            s_i32_0 = l19;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l19;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                    s_i64_1 = 127i64;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l38 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                    s_i32_1 = l39;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l39;
                    l40 = s_i32_0;
                    s_i64_0 = l1;
                    l41 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                    l42 = s_i32_0;
                    s_i32_0 = l42;
                    s_i32_1 = l38;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i32_1 = l40;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i64_1 = l41;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l42;
                    l43 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l43;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l10;
            s_i32_1 = l19;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 0u32)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_1, host);
            vm.exit_call();
            let __t33 = __call_res?;
            s_i32_1 = __t33;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = 0i32;
    l44 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_0 = __t34;
    l45 = s_i32_0;
    s_i32_0 = l45;
    s_i32_1 = l45;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l45;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l45;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l45;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l45;
    l46 = s_i32_0;
    s_i64_0 = l1;
    l47 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    l48 = s_i32_0;
    s_i32_0 = l48;
    s_i32_1 = l44;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l48;
    s_i32_1 = l46;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l48;
    s_i64_1 = l47;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l48;
    l49 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l49;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_1311126ba2b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = 5i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l6;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i64_0 = l1;
            l8 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i64_1 = l8;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l9;
            l10 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l10;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    s_i32_1 = 260i32;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i64_1 = l1;
            s_i64_2 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i64_1 = __t6;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            s_i32_1 = 262i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i64_1 = l1;
                    s_i64_2 = 3i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i64_1 = __t9;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_0 = __t11;
                    s_i32_1 = 263i32;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l11 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l12 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
            l13 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = l13;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l13;
            l14 = s_i32_0;
            s_i64_0 = l1;
            l15 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            l16 = s_i32_0;
            s_i32_0 = l16;
            s_i32_1 = l11;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = l12;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = l14;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i64_1 = l15;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l16;
            l17 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l17;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    s_i64_2 = 2i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    l18 = s_i32_0;
    s_i64_0 = l3;
    s_i64_1 = l1;
    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_0 = __t16;
    l19 = s_i32_0;
    s_i64_0 = l1;
    s_i64_1 = 4i64;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    l20 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l20;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i32_0 = l0;
            s_i64_1 = l20;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            l21 = s_i32_0;
            s_i32_0 = l21;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            l22 = s_i32_0;
            s_i32_0 = l22;
            s_i32_1 = 261i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l23 = s_i32_0;
                    s_i32_0 = l18;
                    l24 = s_i32_0;
                    s_i32_0 = l19;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    l25 = s_i32_0;
                    s_i64_0 = l20;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l26 = s_i64_0;
                    s_i32_0 = 24i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                    s_i32_1 = l23;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = l24;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = l25;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i64_1 = l26;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l27;
                    l28 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l28;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l22;
            s_i32_1 = 2239i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = l20;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l29 = s_i64_0;
                    s_i64_0 = l29;
                    s_i64_1 = l3;
                    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l30 = s_i32_0;
                            s_i64_0 = 0i64;
                            s_i64_1 = 0i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t21 = __call_res?;
                            s_i32_0 = __t21;
                            l31 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i32_0 = __t22;
                            l32 = s_i32_0;
                            s_i32_0 = l32;
                            s_i32_1 = l32;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l32;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l32;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l32;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l32;
                            l33 = s_i32_0;
                            s_i64_0 = l1;
                            l34 = s_i64_0;
                            s_i32_0 = 24i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t23 = __call_res?;
                            s_i32_0 = __t23;
                            l35 = s_i32_0;
                            s_i32_0 = l35;
                            s_i32_1 = l30;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l35;
                            s_i32_1 = l31;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l35;
                            s_i32_1 = l33;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l35;
                            s_i64_1 = l34;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l35;
                            l36 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l36;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l29;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_0 = __t24;
                    l37 = s_i32_0;
                    s_i32_0 = l37;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                    vm.exit_call();
                    let __t25 = __call_res?;
                    s_i32_0 = __t25;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l20;
                            s_i64_1 = 2i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l38 = s_i64_0;
                            s_i64_0 = l38;
                            s_i64_1 = l3;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l39 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    s_i64_1 = 0i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t26 = __call_res?;
                                    s_i32_0 = __t26;
                                    l40 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t27 = __call_res?;
                                    s_i32_0 = __t27;
                                    l41 = s_i32_0;
                                    s_i32_0 = l41;
                                    s_i32_1 = l41;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l41;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l41;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l41;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l41;
                                    l42 = s_i32_0;
                                    s_i64_0 = l1;
                                    l43 = s_i64_0;
                                    s_i32_0 = 24i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t28 = __call_res?;
                                    s_i32_0 = __t28;
                                    l44 = s_i32_0;
                                    s_i32_0 = l44;
                                    s_i32_1 = l39;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    s_i32_1 = l40;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    s_i32_1 = l42;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    s_i64_1 = l43;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l44;
                                    l45 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l45;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l19;
                            s_i32_1 = l0;
                            s_i64_2 = l38;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, host);
                            vm.exit_call();
                            let __t29 = __call_res?;
                            s_i32_1 = __t29;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l20;
                            s_i64_1 = 3i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l20 = s_i64_0;
                        } else {
                            s_i32_0 = l19;
                            s_i32_1 = l37;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l20;
                            s_i64_1 = 2i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l20 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_0 = l22;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l20;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l46 = s_i64_0;
                            s_i64_0 = l46;
                            s_i64_1 = l3;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l47 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    s_i64_1 = 0i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t30 = __call_res?;
                                    s_i32_0 = __t30;
                                    l48 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t31 = __call_res?;
                                    s_i32_0 = __t31;
                                    l49 = s_i32_0;
                                    s_i32_0 = l49;
                                    s_i32_1 = l49;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l49;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l49;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l49;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l49;
                                    l50 = s_i32_0;
                                    s_i64_0 = l1;
                                    l51 = s_i64_0;
                                    s_i32_0 = 24i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t32 = __call_res?;
                                    s_i32_0 = __t32;
                                    l52 = s_i32_0;
                                    s_i32_0 = l52;
                                    s_i32_1 = l47;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l52;
                                    s_i32_1 = l48;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l52;
                                    s_i32_1 = l50;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l52;
                                    s_i64_1 = l51;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l52;
                                    l53 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l53;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l19;
                            s_i32_1 = l0;
                            s_i64_2 = l46;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, host);
                            vm.exit_call();
                            let __t33 = __call_res?;
                            s_i32_1 = __t33;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l20;
                            s_i64_1 = 2i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l20 = s_i64_0;
                        } else {
                            s_i32_0 = l19;
                            s_i32_1 = l21;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l20;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l20 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = 0i32;
    l54 = s_i32_0;
    s_i64_0 = 0i64;
    s_i64_1 = 0i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_0 = __t34;
    l55 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    l56 = s_i32_0;
    s_i32_0 = l56;
    s_i32_1 = l56;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l56;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l56;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l56;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l56;
    l57 = s_i32_0;
    s_i64_0 = l1;
    l58 = s_i64_0;
    s_i32_0 = 24i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t36 = __call_res?;
    s_i32_0 = __t36;
    l59 = s_i32_0;
    s_i32_0 = l59;
    s_i32_1 = l54;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l59;
    s_i32_1 = l55;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l59;
    s_i32_1 = l57;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l59;
    s_i64_1 = l58;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l59;
    l60 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l60;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_ffd4da985b39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = 4i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = 0i32;
            l5 = s_i32_0;
            s_i32_0 = 0i32;
            l6 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l7;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i64_0 = l1;
            l9 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l8;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i64_1 = l9;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l10;
            l11 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l11;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    s_i32_1 = 6i32;
    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l12 = s_i32_0;
            s_i32_0 = 0i32;
            l13 = s_i32_0;
            s_i32_0 = 0i32;
            l14 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = l15;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l15;
            l16 = s_i32_0;
            s_i64_0 = l1;
            l17 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l18 = s_i32_0;
            s_i32_0 = l18;
            s_i32_1 = l12;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l14;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l16;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i64_1 = l17;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l18;
            l19 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l19;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    s_i64_2 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i64_1 = __t7;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l20 = s_i32_0;
    s_i32_0 = l20;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l21 = s_i32_0;
            s_i32_0 = 0i32;
            l22 = s_i32_0;
            s_i32_0 = 0i32;
            l23 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l24 = s_i32_0;
            s_i32_0 = l24;
            s_i32_1 = l24;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l24;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l24;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l24;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l24;
            l25 = s_i32_0;
            s_i64_0 = l1;
            l26 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l27 = s_i32_0;
            s_i32_0 = l27;
            s_i32_1 = l21;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = l22;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = l23;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = l25;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i64_1 = l26;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l27;
            l28 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l28;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l20;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l29 = s_i32_0;
    s_i64_0 = l1;
    s_i64_1 = 2i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i64_0 = __t13;
    l30 = s_i64_0;
    s_i32_0 = 0i32;
    l31 = s_i32_0;
    s_i32_0 = l0;
    s_i64_1 = l30;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t14 = __call_res?;
    s_i32_0 = __t14;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    s_i32_1 = 11i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l31 = s_i32_0;
            s_i64_0 = l30;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i64_0 = __t16;
            l30 = s_i64_0;
        } else {
        }
    }
    s_i64_0 = 22i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host);
    vm.exit_call();
    let __t17 = __call_res?;
    s_i32_0 = __t17;
    l32 = s_i32_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l30;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i32_0 = l0;
            s_i64_1 = l30;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            l33 = s_i32_0;
            s_i32_0 = l33;
            s_i32_1 = 7i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l32;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    s_i64_1 = 0i64;
                    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l34 = s_i32_0;
                            s_i32_0 = 0i32;
                            l35 = s_i32_0;
                            s_i32_0 = 0i32;
                            l36 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t20 = __call_res?;
                            s_i32_0 = __t20;
                            l37 = s_i32_0;
                            s_i32_0 = l37;
                            s_i32_1 = l37;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l37;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l37;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l37;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l37;
                            l38 = s_i32_0;
                            s_i64_0 = l1;
                            l39 = s_i64_0;
                            s_i32_0 = 24i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t21 = __call_res?;
                            s_i32_0 = __t21;
                            l40 = s_i32_0;
                            s_i32_0 = l40;
                            s_i32_1 = l34;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l40;
                            s_i32_1 = l35;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l40;
                            s_i32_1 = l36;
                            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l40;
                            s_i32_1 = l38;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l40;
                            s_i64_1 = l39;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l40;
                            l41 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l41;
                            return Ok(s_i32_0);
                        } else {
                            s_i32_0 = 1i32;
                            l42 = s_i32_0;
                            s_i32_0 = l29;
                            l43 = s_i32_0;
                            s_i32_0 = l31;
                            l44 = s_i32_0;
                            s_i32_0 = l32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i32_0 = __t22;
                            l45 = s_i32_0;
                            s_i64_0 = l30;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t23 = __call_res?;
                            s_i64_0 = __t23;
                            l46 = s_i64_0;
                            s_i32_0 = 24i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t24 = __call_res?;
                            s_i32_0 = __t24;
                            l47 = s_i32_0;
                            s_i32_0 = l47;
                            s_i32_1 = l42;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = l43;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = l44;
                            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = l45;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i64_1 = l46;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l47;
                            l48 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l48;
                            return Ok(s_i32_0);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l33;
            s_i32_1 = 127i32;
            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l33;
                    s_i32_1 = 190i32;
                    s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l49 = s_i32_0;
                    s_i32_0 = 0i32;
                    l50 = s_i32_0;
                    s_i32_0 = 0i32;
                    l51 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t25 = __call_res?;
                    s_i32_0 = __t25;
                    l52 = s_i32_0;
                    s_i32_0 = l52;
                    s_i32_1 = l52;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l52;
                    l53 = s_i32_0;
                    s_i64_0 = l1;
                    l54 = s_i64_0;
                    s_i32_0 = 24i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l55 = s_i32_0;
                    s_i32_0 = l55;
                    s_i32_1 = l49;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i32_1 = l50;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i32_1 = l51;
                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i32_1 = l53;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i64_1 = l54;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l55;
                    l56 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l56;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l32;
            s_i32_1 = l33;
            s_i32_2 = 127i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_1 = __t27;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_1 = __t28;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l30;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i64_0 = __t29;
            l30 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = 0i32;
    l57 = s_i32_0;
    s_i32_0 = 0i32;
    l58 = s_i32_0;
    s_i32_0 = 0i32;
    l59 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t30 = __call_res?;
    s_i32_0 = __t30;
    l60 = s_i32_0;
    s_i32_0 = l60;
    s_i32_1 = l60;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l60;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l60;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l60;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l60;
    l61 = s_i32_0;
    s_i64_0 = l1;
    l62 = s_i64_0;
    s_i32_0 = 24i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t31 = __call_res?;
    s_i32_0 = __t31;
    l63 = s_i32_0;
    s_i32_0 = l63;
    s_i32_1 = l57;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l63;
    s_i32_1 = l58;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l63;
    s_i32_1 = l59;
    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l63;
    s_i32_1 = l61;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l63;
    s_i64_1 = l62;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l63;
    l64 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l64;
    return Ok(s_i32_0);
    }

    pub fn f_d7ef0843fd18(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i64_0 = -1i64;
    s_i64_1 = 288230376151711743i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    l3 = s_i32_0;
    s_i32_0 = l0;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = 0i32;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l5;
            s_i32_1 = l7;
            s_i32_2 = 1i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i32_0 = l2;
                s_i32_1 = l3;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t1 = __call_res?;
                s_i32_0 = __t1;
                s_i32_0 = ops::i32_eqz(s_i32_0);
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 0i32;
                        l9 = s_i32_0;
                        s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                        l10 = s_i32_0;
                        s_i32_0 = 8i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                        vm.exit_call();
                        let __t2 = __call_res?;
                        s_i32_0 = __t2;
                        l11 = s_i32_0;
                        s_i32_0 = l11;
                        s_i32_1 = l9;
                        ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                        s_i32_0 = l11;
                        s_i32_1 = l10;
                        ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                        s_i32_0 = l11;
                        l12 = s_i32_0;
                        s_i32_0 = l1;
                        vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                        s_i32_0 = l12;
                        return Ok(s_i32_0);
                    } else {
                    }
                }
                s_i32_0 = l3;
                s_i32_1 = 6i32;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t3 = __call_res?;
                s_i32_0 = __t3;
                s_i32_1 = l8;
                s_i32_2 = 255i32;
                s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_1, host);
                vm.exit_call();
                let __t4 = __call_res?;
                s_i32_1 = __t4;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t5 = __call_res?;
                s_i32_0 = __t5;
                l3 = s_i32_0;
            }
            s_i32_0 = l7;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l7 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = 1i32;
    l13 = s_i32_0;
    s_i32_0 = l3;
    l14 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l15 = s_i32_0;
    s_i32_0 = l15;
    s_i32_1 = l13;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l15;
    s_i32_1 = l14;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l15;
    l16 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l16;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_53b3fdc203bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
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
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i64_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i32_1 = 203i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l5;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i64_0 = l1;
            l7 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i64_1 = l7;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l9;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    s_i64_2 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i64_1 = __t4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l10 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l10;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 199i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l10;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 8u32)?;
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l11 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l12;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l12;
            l13 = s_i32_0;
            s_i64_0 = l1;
            l14 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = l11;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i64_1 = l14;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l15;
            l16 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l16;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l17 = s_i32_0;
    s_i32_0 = l17;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l17;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l18 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l19 = s_i32_0;
            s_i32_0 = l19;
            s_i32_1 = l19;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l19;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l19;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l19;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l19;
            l20 = s_i32_0;
            s_i64_0 = l1;
            l21 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l22 = s_i32_0;
            s_i32_0 = l22;
            s_i32_1 = l18;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = l20;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i64_1 = l21;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l22;
            l23 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l23;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l17;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l24 = s_i64_0;
    s_i64_0 = l24;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_0 = __t11;
    l25 = s_i32_0;
    s_i32_0 = l10;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 16u32)?;
    l26 = s_i64_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l26;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_8;
            }
            s_i32_0 = l0;
            s_i64_1 = l26;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
            s_i32_1 = 204i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = l25;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    s_i64_1 = l24;
                    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l27 = s_i32_0;
                            s_i32_0 = l25;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host);
                            vm.exit_call();
                            let __t14 = __call_res?;
                            s_i32_0 = __t14;
                            l28 = s_i32_0;
                            s_i64_0 = l26;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i64_0 = __t15;
                            l29 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t16 = __call_res?;
                            s_i32_0 = __t16;
                            l30 = s_i32_0;
                            s_i32_0 = l30;
                            s_i32_1 = l27;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l30;
                            s_i32_1 = l28;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l30;
                            s_i64_1 = l29;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l30;
                            l31 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l31;
                            return Ok(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                            l32 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t17 = __call_res?;
                            s_i32_0 = __t17;
                            l33 = s_i32_0;
                            s_i32_0 = l33;
                            s_i32_1 = l33;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l33;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l33;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l33;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l33;
                            l34 = s_i32_0;
                            s_i64_0 = l1;
                            l35 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t18 = __call_res?;
                            s_i32_0 = __t18;
                            l36 = s_i32_0;
                            s_i32_0 = l36;
                            s_i32_1 = l32;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l36;
                            s_i32_1 = l34;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l36;
                            s_i64_1 = l35;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l36;
                            l37 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l37;
                            return Ok(s_i32_0);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = l26;
            s_i64_1 = 4i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i64_0 = __t19;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l38 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                    s_i32_1 = l39;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l39;
                    l40 = s_i32_0;
                    s_i64_0 = l1;
                    l41 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_0 = __t21;
                    l42 = s_i32_0;
                    s_i32_0 = l42;
                    s_i32_1 = l38;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i32_1 = l40;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i64_1 = l41;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l42;
                    l43 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l43;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l26;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_0 = __t22;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            l44 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l26;
            s_i64_2 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i64_1 = __t24;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            l45 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l26;
            s_i64_2 = 2i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i64_1 = __t27;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_0 = __t29;
            l46 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l26;
            s_i64_2 = 3i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i64_1 = __t30;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_0 = __t31;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t32 = __call_res?;
            s_i32_0 = __t32;
            l47 = s_i32_0;
            s_i32_0 = l44;
            s_i32_1 = 127i32;
            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l44;
                    s_i32_1 = 190i32;
                    s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l45;
                            s_i32_1 = 127i32;
                            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l45;
                                    s_i32_1 = 190i32;
                                    s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l48 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    l49 = s_i32_0;
                    s_i32_0 = l49;
                    s_i32_1 = l49;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l49;
                    l50 = s_i32_0;
                    s_i64_0 = l1;
                    l51 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_0 = __t34;
                    l52 = s_i32_0;
                    s_i32_0 = l52;
                    s_i32_1 = l48;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = l50;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i64_1 = l51;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l52;
                    l53 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l53;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l44;
            s_i32_1 = 127i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i32_0 = __t35;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            l54 = s_i32_0;
            s_i32_0 = l45;
            s_i32_1 = 127i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_0 = __t37;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_0 = __t38;
            l55 = s_i32_0;
            s_i32_0 = l25;
            s_i32_1 = l54;
            s_i32_2 = 2i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_1 = __t39;
            s_i32_2 = l55;
            s_i32_3 = 4i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t40 = __call_res?;
            s_i32_2 = __t40;
            s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
            s_i32_2 = 255i32;
            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l46;
            s_i32_1 = 195i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = l47;
                    s_i32_1 = 195i32;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l56 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t41 = __call_res?;
                            s_i32_0 = __t41;
                            l57 = s_i32_0;
                            s_i32_0 = l57;
                            s_i32_1 = l57;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l57;
                            l58 = s_i32_0;
                            s_i64_0 = l1;
                            l59 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t42 = __call_res?;
                            s_i32_0 = __t42;
                            l60 = s_i32_0;
                            s_i32_0 = l60;
                            s_i32_1 = l56;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l60;
                            s_i32_1 = l58;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l60;
                            s_i64_1 = l59;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l60;
                            l61 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l61;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = l46;
                    s_i32_1 = 127i32;
                    s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l46;
                            s_i32_1 = 190i32;
                            s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l62 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t43 = __call_res?;
                            s_i32_0 = __t43;
                            l63 = s_i32_0;
                            s_i32_0 = l63;
                            s_i32_1 = l63;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l63;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l63;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l63;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l63;
                            l64 = s_i32_0;
                            s_i64_0 = l1;
                            l65 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t44 = __call_res?;
                            s_i32_0 = __t44;
                            l66 = s_i32_0;
                            s_i32_0 = l66;
                            s_i32_1 = l62;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l66;
                            s_i32_1 = l64;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l66;
                            vm.deduct_1(host)?;
                            s_i64_1 = l65;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l66;
                            l67 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l67;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l46;
                    s_i32_1 = 127i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t45 = __call_res?;
                    s_i32_0 = __t45;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_0 = __t46;
                    l68 = s_i32_0;
                    s_i32_0 = l25;
                    s_i32_1 = l55;
                    s_i32_2 = 15i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = 4i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t47 = __call_res?;
                    s_i32_1 = __t47;
                    s_i32_2 = l68;
                    s_i32_3 = 2i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_2, s_i32_3, host);
                    vm.exit_call();
                    let __t48 = __call_res?;
                    s_i32_2 = __t48;
                    s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                    s_i32_2 = 255i32;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l47;
                    s_i32_1 = 195i32;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l47;
                            s_i32_1 = 127i32;
                            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l47;
                                    s_i32_1 = 190i32;
                                    s_i32_0 = ops::i32_gt_u(s_i32_0, s_i32_1);
                                }
                            }
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    vm.deduct_1(host)?;
                                    l69 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t49 = __call_res?;
                                    s_i32_0 = __t49;
                                    l70 = s_i32_0;
                                    s_i32_0 = l70;
                                    s_i32_1 = l70;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l70;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l70;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l70;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l70;
                                    l71 = s_i32_0;
                                    s_i64_0 = l1;
                                    l72 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t50 = __call_res?;
                                    s_i32_0 = __t50;
                                    l73 = s_i32_0;
                                    s_i32_0 = l73;
                                    s_i32_1 = l69;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l73;
                                    s_i32_1 = l71;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l73;
                                    s_i64_1 = l72;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l73;
                                    l74 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l74;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l47;
                            vm.deduct_1(host)?;
                            s_i32_1 = 127i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t51 = __call_res?;
                            s_i32_0 = __t51;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
                            vm.exit_call();
                            let __t52 = __call_res?;
                            s_i32_0 = __t52;
                            l75 = s_i32_0;
                            s_i32_0 = l25;
                            s_i32_1 = l68;
                            s_i32_2 = 3i32;
                            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                            s_i32_2 = 255i32;
                            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                            s_i32_2 = 6i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_1, s_i32_2, host);
                            vm.exit_call();
                            let __t53 = __call_res?;
                            s_i32_1 = __t53;
                            s_i32_2 = l75;
                            s_i32_1 = ops::i32_or(s_i32_1, s_i32_2);
                            s_i32_2 = 255i32;
                            s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                        }
                    }
                }
            }
            s_i64_0 = l26;
            s_i64_1 = 4i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t54 = __call_res?;
            s_i64_0 = __t54;
            l26 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = 0i32;
    l76 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t55 = __call_res?;
    s_i32_0 = __t55;
    l77 = s_i32_0;
    s_i32_0 = l77;
    s_i32_1 = l77;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l77;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l77;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l77;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l77;
    l78 = s_i32_0;
    s_i64_0 = l1;
    l79 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t56 = __call_res?;
    s_i32_0 = __t56;
    l80 = s_i32_0;
    s_i32_0 = l80;
    s_i32_1 = l76;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l80;
    s_i32_1 = l78;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l80;
    s_i64_1 = l79;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l80;
    l81 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l81;
    return Ok(s_i32_0);
    }

    pub fn f_3785e118bd09(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l3 = s_i32_0;
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = 128i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = 1i64;
            l5 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l5;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 194i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = 0i64;
            l6 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l6;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 224i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = 2i64;
            l7 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l7;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 240i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = 3i64;
            l8 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l8;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 248i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_0 = 4i64;
            l9 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l9;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 252i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i64_0 = 5i64;
            l10 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l10;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 254i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_0 = 6i64;
            l11 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l11;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_1 = 254i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i64_0 = 7i64;
            l12 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l12;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i64_0 = l1;
    s_i64_1 = 1i64;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    l13 = s_i64_0;
    s_i64_0 = l13;
    s_i64_1 = l2;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i64_0 = 0i64;
            l14 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l14;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l13;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    l15 = s_i32_0;
    s_i32_0 = l15;
    s_i32_1 = 192i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i32_1 = 255i32;
    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
    s_i32_1 = 128i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i64_0 = 0i64;
            l16 = s_i64_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i64_0 = l16;
            return Ok(s_i64_0);
        } else {
        }
    }
    s_i64_0 = 8i64;
    s_i32_1 = l15;
    s_i32_2 = 2i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_1 = __t11;
    s_i32_2 = 15i32;
    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
    s_i32_2 = 255i32;
    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
    s_i32_2 = 255i32;
    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    l17 = s_i64_0;
    s_i32_0 = l3;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i64_0 = l17;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_617873c94c28(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i64_1 = 20i64;
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l3 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l4 = s_i32_0;
            s_i32_0 = l4;
            s_i32_1 = l4;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l4;
            l5 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l2;
    s_i64_1 = 4i64;
    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
    l8 = s_i64_0;
    s_i32_0 = l0;
    s_i64_1 = 0i64;
    s_i64_2 = 16i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    s_i32_1 = 21i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_1 = __t3;
    l9 = s_i32_1;
    s_i32_1 = l9;
    s_i32_2 = l9;
    s_i32_3 = 16i32;
    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 5i32;
    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 5i32;
    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 1i32;
    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 244i32;
    ops::i32_store8(vm, 0, s_i32_1, 16u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 144i32;
    ops::i32_store8(vm, 0, s_i32_1, 17u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 132i32;
    ops::i32_store8(vm, 0, s_i32_1, 18u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 132i32;
    ops::i32_store8(vm, 0, s_i32_1, 19u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 244i32;
    ops::i32_store8(vm, 0, s_i32_1, 20u32, s_i32_2)?;
    s_i32_1 = l9;
    s_i32_2 = 21i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_2 = __t4;
    l10 = s_i32_2;
    s_i32_2 = l10;
    s_i32_3 = l10;
    s_i32_4 = 16i32;
    s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
    ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 5i32;
    ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 5i32;
    ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 1i32;
    ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 144i32;
    ops::i32_store8(vm, 0, s_i32_2, 16u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 132i32;
    ops::i32_store8(vm, 0, s_i32_2, 17u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 134i32;
    ops::i32_store8(vm, 0, s_i32_2, 18u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 244i32;
    ops::i32_store8(vm, 0, s_i32_2, 19u32, s_i32_3)?;
    s_i32_2 = l10;
    s_i32_3 = 144i32;
    ops::i32_store8(vm, 0, s_i32_2, 20u32, s_i32_3)?;
    s_i32_2 = l10;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_1 = __t5;
    s_i32_2 = 19i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_2 = __t6;
    l11 = s_i32_2;
    s_i32_2 = l11;
    s_i32_3 = l11;
    s_i32_4 = 16i32;
    s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
    ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
    s_i32_2 = l11;
    s_i32_3 = 3i32;
    ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
    s_i32_2 = l11;
    s_i32_3 = 3i32;
    ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
    s_i32_2 = l11;
    s_i32_3 = 1i32;
    ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
    s_i32_2 = l11;
    s_i32_3 = 132i32;
    ops::i32_store8(vm, 0, s_i32_2, 16u32, s_i32_3)?;
    s_i32_2 = l11;
    s_i32_3 = 136i32;
    ops::i32_store8(vm, 0, s_i32_2, 17u32, s_i32_3)?;
    s_i32_2 = l11;
    s_i32_3 = 244i32;
    ops::i32_store8(vm, 0, s_i32_2, 18u32, s_i32_3)?;
    s_i32_2 = l11;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_1 = __t7;
    s_i32_2 = 19i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_2 = __t8;
    l12 = s_i32_2;
    s_i32_2 = l12;
    s_i32_3 = l12;
    s_i32_4 = 16i32;
    s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
    ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
    s_i32_2 = l12;
    s_i32_3 = 3i32;
    ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
    s_i32_2 = l12;
    s_i32_3 = 3i32;
    ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
    s_i32_2 = l12;
    s_i32_3 = 1i32;
    ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
    s_i32_2 = l12;
    s_i32_3 = 144i32;
    ops::i32_store8(vm, 0, s_i32_2, 16u32, s_i32_3)?;
    s_i32_2 = l12;
    s_i32_3 = 132i32;
    ops::i32_store8(vm, 0, s_i32_2, 17u32, s_i32_3)?;
    s_i32_2 = l12;
    s_i32_3 = 135i32;
    ops::i32_store8(vm, 0, s_i32_2, 18u32, s_i32_3)?;
    s_i32_2 = l12;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_1 = __t9;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i64_1 = l8;
            s_i64_2 = l2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            s_i32_1 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_1 = __t12;
            l13 = s_i32_1;
            s_i32_1 = l13;
            s_i32_2 = l13;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 4i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 4i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 244i32;
            ops::i32_store8(vm, 0, s_i32_1, 16u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 144i32;
            ops::i32_store8(vm, 0, s_i32_1, 17u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 132i32;
            ops::i32_store8(vm, 0, s_i32_1, 18u32, s_i32_2)?;
            s_i32_1 = l13;
            s_i32_2 = 133i32;
            ops::i32_store8(vm, 0, s_i32_1, 19u32, s_i32_2)?;
            s_i32_1 = l13;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l14 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = l15;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l15;
            l16 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_0 = __t15;
            l17 = s_i32_0;
            s_i32_0 = l17;
            s_i32_1 = l14;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i32_1 = l16;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l17;
            l18 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l18;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l8;
    s_i64_1 = 16i64;
    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_0 = __t16;
    vm.deduct_1(host)?;
    l19 = s_i32_0;
    s_i64_0 = 16i64;
    l20 = s_i64_0;
    s_i32_0 = 0i32;
    l21 = s_i32_0;
    s_i64_0 = 16i64;
    l22 = s_i64_0;
    s_i64_0 = l8;
    s_i64_1 = 5i64;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = l8;
            s_i64_1 = 5i64;
            s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l23 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l22;
            s_i64_1 = l23;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i32_0 = l0;
            s_i64_1 = l22;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            l24 = s_i32_0;
            s_i32_0 = l24;
            s_i32_1 = 244i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l22;
                    s_i64_2 = 2i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    l25 = s_i32_0;
                    s_i32_0 = l25;
                    s_i32_1 = 131i32;
                    s_i32_0 = ops::i32_sub(s_i32_0, s_i32_1);
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l22;
                            s_i64_2 = 1i64;
                            s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t19 = __call_res?;
                            s_i32_0 = __t19;
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 144i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l0;
                                    s_i64_1 = l22;
                                    s_i64_2 = 3i64;
                                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t20 = __call_res?;
                                    s_i32_0 = __t20;
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    l26 = s_i32_0;
                                    s_i32_0 = l25;
                                    s_i32_1 = 131i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l26;
                                            s_i32_1 = 191i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                            l21 = s_i32_0;
                                            s_i64_0 = l22;
                                            s_i64_1 = l20;
                                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = l19;
                                                    s_i32_1 = l0;
                                                    s_i64_2 = l20;
                                                    s_i64_3 = l22;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, s_i32_1, s_i64_2, s_i64_3, host);
                                                    vm.exit_call();
                                                    let __t21 = __call_res?;
                                                    s_i32_1 = __t21;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
                                                    vm.exit_call();
                                                    __call_res?;
                                                } else {
                                                }
                                            }
                                            s_i64_0 = l22;
                                            s_i64_1 = 4i64;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l22 = s_i64_0;
                                            s_i64_0 = l22;
                                            l20 = s_i64_0;
                                            s_i32_0 = l0;
                                            s_i64_1 = l22;
                                            s_i64_2 = l8;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host);
                                            vm.exit_call();
                                            let __t22 = __call_res?;
                                            s_i64_0 = __t22;
                                            l27 = s_i64_0;
                                            s_i64_0 = l27;
                                            s_i64_1 = 0i64;
                                            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i64_0 = l22;
                                                    s_i64_1 = l27;
                                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                    s_i64_1 = l8;
                                                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 0i32;
                                                    l28 = s_i32_0;
                                                    s_i32_0 = 16i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t23 = __call_res?;
                                                    s_i32_0 = __t23;
                                                    l29 = s_i32_0;
                                                    s_i32_0 = l29;
                                                    s_i32_1 = l29;
                                                    s_i32_2 = 16i32;
                                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l29;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l29;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                                    s_i32_0 = l29;
                                                    s_i32_1 = 1i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                                    s_i32_0 = l29;
                                                    l30 = s_i32_0;
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t24 = __call_res?;
                                                    s_i32_0 = __t24;
                                                    l31 = s_i32_0;
                                                    s_i32_0 = l31;
                                                    s_i32_1 = l28;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l31;
                                                    s_i32_1 = l30;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l31;
                                                    l32 = s_i32_0;
                                                    s_i32_0 = l1;
                                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                                    s_i32_0 = l32;
                                                    return Ok(s_i32_0);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = l22;
                                            s_i64_1 = l27;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l22 = s_i64_0;
                                            continue 'blk_6;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = l25;
                                    s_i32_1 = 132i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l26;
                                            s_i32_1 = 133i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 0i32;
                                            l33 = s_i32_0;
                                            s_i32_0 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t25 = __call_res?;
                                            s_i32_0 = __t25;
                                            l34 = s_i32_0;
                                            s_i32_0 = l34;
                                            s_i32_1 = l34;
                                            s_i32_2 = 16i32;
                                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l34;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l34;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                            s_i32_0 = l34;
                                            s_i32_1 = 1i32;
                                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                            s_i32_0 = l34;
                                            l35 = s_i32_0;
                                            s_i32_0 = 8i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t26 = __call_res?;
                                            s_i32_0 = __t26;
                                            l36 = s_i32_0;
                                            s_i32_0 = l36;
                                            s_i32_1 = l33;
                                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l36;
                                            s_i32_1 = l35;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l36;
                                            l37 = s_i32_0;
                                            s_i32_0 = l1;
                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                            s_i32_0 = l37;
                                            return Ok(s_i32_0);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = l22;
                    s_i64_1 = 4i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                } else {
                    s_i32_0 = l24;
                    s_i32_1 = 248i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l22;
                            s_i64_1 = 5i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l22 = s_i64_0;
                        } else {
                            s_i32_0 = l24;
                            s_i32_1 = 128i32;
                            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l22;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l22 = s_i64_0;
                                } else {
                                    s_i32_0 = l0;
                                    s_i64_1 = l22;
                                    s_i64_2 = l8;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t27 = __call_res?;
                                    s_i64_0 = __t27;
                                    l38 = s_i64_0;
                                    s_i64_0 = l38;
                                    s_i64_1 = 0i64;
                                    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i64_0 = l22;
                                            s_i64_1 = l38;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            s_i64_1 = l8;
                                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 0i32;
                                            l39 = s_i32_0;
                                            s_i32_0 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t28 = __call_res?;
                                            s_i32_0 = __t28;
                                            l40 = s_i32_0;
                                            s_i32_0 = l40;
                                            s_i32_1 = l40;
                                            s_i32_2 = 16i32;
                                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l40;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l40;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                            s_i32_0 = l40;
                                            s_i32_1 = 1i32;
                                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                            s_i32_0 = l40;
                                            l41 = s_i32_0;
                                            s_i32_0 = 8i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t29 = __call_res?;
                                            s_i32_0 = __t29;
                                            l42 = s_i32_0;
                                            s_i32_0 = l42;
                                            s_i32_1 = l39;
                                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l42;
                                            s_i32_1 = l41;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l42;
                                            l43 = s_i32_0;
                                            s_i32_0 = l1;
                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                            s_i32_0 = l43;
                                            return Ok(s_i32_0);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = l22;
                                    s_i64_1 = l38;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l22 = s_i64_0;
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
            s_i64_0 = l22;
            s_i64_1 = l8;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_21;
            }
            s_i32_0 = l0;
            s_i64_1 = l22;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            l44 = s_i32_0;
            s_i32_0 = l44;
            s_i32_1 = 244i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i64_0 = l22;
                    s_i64_1 = 4i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l45 = s_i64_0;
                    s_i64_0 = l45;
                    s_i64_1 = l8;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l46 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t31 = __call_res?;
                            s_i32_0 = __t31;
                            l47 = s_i32_0;
                            s_i32_0 = l47;
                            s_i32_1 = l47;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l47;
                            l48 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t32 = __call_res?;
                            s_i32_0 = __t32;
                            l49 = s_i32_0;
                            s_i32_0 = l49;
                            s_i32_1 = l46;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l49;
                            s_i32_1 = l48;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l49;
                            l50 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l50;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l22;
                    s_i64_2 = 2i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                    l51 = s_i32_0;
                    s_i32_0 = l51;
                    s_i32_1 = 131i32;
                    s_i32_0 = ops::i32_sub(s_i32_0, s_i32_1);
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l22;
                            s_i64_2 = 1i64;
                            s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t34 = __call_res?;
                            s_i32_0 = __t34;
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                            s_i32_1 = 144i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l0;
                                    s_i64_1 = l22;
                                    s_i64_2 = 3i64;
                                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t35 = __call_res?;
                                    s_i32_0 = __t35;
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                                    l52 = s_i32_0;
                                    s_i32_0 = l51;
                                    s_i32_1 = 131i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l52;
                                            s_i32_1 = 191i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                            l21 = s_i32_0;
                                            s_i64_0 = l22;
                                            s_i64_1 = l20;
                                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                            'blk_29: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = l19;
                                                    s_i32_1 = l0;
                                                    s_i64_2 = l20;
                                                    s_i64_3 = l22;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, s_i32_1, s_i64_2, s_i64_3, host);
                                                    vm.exit_call();
                                                    let __t36 = __call_res?;
                                                    s_i32_1 = __t36;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
                                                    vm.exit_call();
                                                    __call_res?;
                                                } else {
                                                }
                                            }
                                            s_i64_0 = l45;
                                            l22 = s_i64_0;
                                            s_i64_0 = l22;
                                            l20 = s_i64_0;
                                            s_i64_0 = l22;
                                            s_i64_1 = l8;
                                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                                            'blk_30: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 0i32;
                                                    l53 = s_i32_0;
                                                    s_i32_0 = 16i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t37 = __call_res?;
                                                    s_i32_0 = __t37;
                                                    l54 = s_i32_0;
                                                    s_i32_0 = l54;
                                                    s_i32_1 = l54;
                                                    s_i32_2 = 16i32;
                                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l54;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l54;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                                    s_i32_0 = l54;
                                                    s_i32_1 = 1i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                                    s_i32_0 = l54;
                                                    l55 = s_i32_0;
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t38 = __call_res?;
                                                    s_i32_0 = __t38;
                                                    l56 = s_i32_0;
                                                    s_i32_0 = l56;
                                                    s_i32_1 = l53;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l56;
                                                    s_i32_1 = l55;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l56;
                                                    l57 = s_i32_0;
                                                    s_i32_0 = l1;
                                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                                    s_i32_0 = l57;
                                                    return Ok(s_i32_0);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = l0;
                                            s_i64_1 = l22;
                                            s_i64_2 = l8;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host);
                                            vm.exit_call();
                                            let __t39 = __call_res?;
                                            s_i64_0 = __t39;
                                            l58 = s_i64_0;
                                            s_i64_0 = l58;
                                            s_i64_1 = 0i64;
                                            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i64_0 = l22;
                                                    s_i64_1 = l58;
                                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                    s_i64_1 = l8;
                                                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 0i32;
                                                    l59 = s_i32_0;
                                                    s_i32_0 = 16i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t40 = __call_res?;
                                                    s_i32_0 = __t40;
                                                    l60 = s_i32_0;
                                                    s_i32_0 = l60;
                                                    s_i32_1 = l60;
                                                    s_i32_2 = 16i32;
                                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l60;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l60;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                                    s_i32_0 = l60;
                                                    s_i32_1 = 1i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                                    s_i32_0 = l60;
                                                    l61 = s_i32_0;
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t41 = __call_res?;
                                                    s_i32_0 = __t41;
                                                    l62 = s_i32_0;
                                                    s_i32_0 = l62;
                                                    s_i32_1 = l59;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l62;
                                                    s_i32_1 = l61;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l62;
                                                    l63 = s_i32_0;
                                                    s_i32_0 = l1;
                                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                                    s_i32_0 = l63;
                                                    return Ok(s_i32_0);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = l22;
                                            s_i64_1 = l58;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l22 = s_i64_0;
                                            continue 'blk_22;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = l51;
                                    s_i32_1 = 132i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l52;
                                            s_i32_1 = 133i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 0i32;
                                            l64 = s_i32_0;
                                            s_i32_0 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t42 = __call_res?;
                                            s_i32_0 = __t42;
                                            l65 = s_i32_0;
                                            s_i32_0 = l65;
                                            s_i32_1 = l65;
                                            s_i32_2 = 16i32;
                                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l65;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l65;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                            s_i32_0 = l65;
                                            s_i32_1 = 1i32;
                                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                            s_i32_0 = l65;
                                            l66 = s_i32_0;
                                            s_i32_0 = 8i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t43 = __call_res?;
                                            s_i32_0 = __t43;
                                            l67 = s_i32_0;
                                            s_i32_0 = l67;
                                            s_i32_1 = l64;
                                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l67;
                                            s_i32_1 = l66;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l67;
                                            l68 = s_i32_0;
                                            s_i32_0 = l1;
                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                            s_i32_0 = l68;
                                            return Ok(s_i32_0);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = l45;
                    vm.deduct_1(host)?;
                    l22 = s_i64_0;
                } else {
                    s_i32_0 = l44;
                    s_i32_1 = 248i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l22;
                            s_i64_1 = 5i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l69 = s_i64_0;
                            s_i64_0 = l69;
                            s_i64_1 = l8;
                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l70 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t44 = __call_res?;
                                    s_i32_0 = __t44;
                                    l71 = s_i32_0;
                                    s_i32_0 = l71;
                                    s_i32_1 = l71;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l71;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l71;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l71;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l71;
                                    l72 = s_i32_0;
                                    s_i32_0 = 8i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t45 = __call_res?;
                                    s_i32_0 = __t45;
                                    l73 = s_i32_0;
                                    s_i32_0 = l73;
                                    s_i32_1 = l70;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l73;
                                    s_i32_1 = l72;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l73;
                                    l74 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l74;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i64_0 = l69;
                            l22 = s_i64_0;
                        } else {
                            s_i32_0 = l44;
                            s_i32_1 = 128i32;
                            s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l22;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l22 = s_i64_0;
                                } else {
                                    s_i32_0 = l0;
                                    s_i64_1 = l22;
                                    s_i64_2 = l8;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t46 = __call_res?;
                                    s_i64_0 = __t46;
                                    l75 = s_i64_0;
                                    s_i64_0 = l75;
                                    s_i64_1 = 0i64;
                                    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                                    'blk_38: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i64_0 = l22;
                                            s_i64_1 = l75;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            s_i64_1 = l8;
                                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                        }
                                    }
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 0i32;
                                            l76 = s_i32_0;
                                            s_i32_0 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t47 = __call_res?;
                                            s_i32_0 = __t47;
                                            l77 = s_i32_0;
                                            s_i32_0 = l77;
                                            s_i32_1 = l77;
                                            s_i32_2 = 16i32;
                                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l77;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l77;
                                            s_i32_1 = 0i32;
                                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                            s_i32_0 = l77;
                                            s_i32_1 = 1i32;
                                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                            s_i32_0 = l77;
                                            l78 = s_i32_0;
                                            s_i32_0 = 8i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t48 = __call_res?;
                                            s_i32_0 = __t48;
                                            l79 = s_i32_0;
                                            s_i32_0 = l79;
                                            s_i32_1 = l76;
                                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l79;
                                            s_i32_1 = l78;
                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                            s_i32_0 = l79;
                                            l80 = s_i32_0;
                                            s_i32_0 = l1;
                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                            s_i32_0 = l80;
                                            return Ok(s_i32_0);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = l22;
                                    s_i64_1 = l75;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l22 = s_i64_0;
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
    s_i32_0 = l21;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_40: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l81 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = 16i64;
            s_i64_2 = l8;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t49 = __call_res?;
            s_i32_0 = __t49;
            l82 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            l83 = s_i32_0;
            s_i32_0 = l83;
            s_i32_1 = l81;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l83;
            s_i32_1 = l82;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l83;
            l84 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l84;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l8;
    s_i64_1 = l20;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_0 = l19;
            s_i32_1 = l0;
            s_i64_2 = l20;
            s_i64_3 = l8;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, s_i32_1, s_i64_2, s_i64_3, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_1 = __t51;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
        } else {
        }
    }
    s_i32_0 = 1i32;
    l85 = s_i32_0;
    s_i32_0 = l19;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
    vm.exit_call();
    let __t52 = __call_res?;
    s_i32_0 = __t52;
    l86 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t53 = __call_res?;
    s_i32_0 = __t53;
    l87 = s_i32_0;
    s_i32_0 = l87;
    s_i32_1 = l85;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l87;
    s_i32_1 = l86;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l87;
    l88 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l88;
    return Ok(s_i32_0);
    }

    pub fn f_6cd6f572509d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    let __t0 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, __t0, host);
    }

    pub fn f_c72082493be8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i64_0 = l1;
    s_i32_1 = l0;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l3 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l1;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l4 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l3;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
        } else {
            s_i32_0 = 0i32;
            l6 = s_i32_0;
            s_i64_0 = 0i64;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l7 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l6;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l9;
    return Ok(s_i32_0);
    }

    pub fn f_f252cdb6d880(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l3 = s_i32_0;
    s_i64_0 = l1;
    s_i64_1 = l2;
    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l2;
            s_i32_1 = l0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l0;
            s_i64_1 = l1;
            s_i64_2 = l2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = 0i32;
            l7 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l8;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l7;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    s_i32_0 = l3;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l11;
    return Ok(s_i32_0);
    }

    pub fn f_9893a1bb0627(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l4 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l4;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                    vm.exit_call();
                    let __t0 = __call_res?;
                    s_i32_0 = __t0;
                    l5 = s_i32_0;
                    s_i32_0 = l5;
                    s_i32_1 = l5;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l5;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l5;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l5;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l5;
                    l6 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l6;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i64_0 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l7 = s_i32_0;
            s_i64_0 = 0i64;
            l8 = s_i64_0;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l8;
                    s_i64_1 = l4;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = l7;
                    s_i32_1 = l1;
                    s_i64_2 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_1, s_i64_2, host);
                    vm.exit_call();
                    let __t2 = __call_res?;
                    s_i32_1 = __t2;
                    l9 = s_i32_1;
                    s_i32_1 = 20i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i32_1 = __t3;
                    l10 = s_i32_1;
                    s_i32_1 = l10;
                    s_i32_2 = l10;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l10;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l10;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l10;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l10;
                    s_i32_2 = l9;
                    ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
                    s_i32_1 = l10;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l8;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i64_0 = __t4;
                    l8 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l11 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l11;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = 4i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l12 = s_i32_0;
    s_i64_0 = 0i64;
    l13 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l13;
            s_i64_1 = l4;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i64_0 = l4;
            s_i64_1 = l13;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i64_0 = __t7;
            l14 = s_i64_0;
            s_i64_0 = l14;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    s_i32_1 = l1;
                    s_i64_2 = l13;
                    s_i64_3 = l4;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_1 = __t8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l12;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l15 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l15;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i64_0 = l14;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i64_0 = __t10;
            l16 = s_i64_0;
            s_i32_0 = 0i32;
            l17 = s_i32_0;
            s_i64_0 = 0i64;
            l18 = s_i64_0;
            s_i64_0 = 0i64;
            l19 = s_i64_0;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l17;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l19;
                            s_i64_1 = l16;
                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_8;
                    }
                    s_i64_0 = l13;
                    s_i64_1 = l19;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i64_0 = __t11;
                    l20 = s_i64_0;
                    s_i32_0 = l1;
                    s_i64_1 = l20;
                    s_i64_2 = l20;
                    s_i64_3 = l3;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i64_2 = __t12;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    s_i32_1 = l0;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l17 = s_i32_0;
                            s_i64_0 = l19;
                            l18 = s_i64_0;
                        } else {
                            s_i64_0 = l19;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i64_0 = __t15;
                            l19 = s_i64_0;
                        }
                    }
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = l17;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    s_i32_1 = l1;
                    s_i64_2 = l13;
                    s_i64_3 = l13;
                    s_i64_4 = l18;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_3, s_i64_4, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i64_3 = __t16;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_1 = __t17;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l13;
                    s_i64_1 = l18;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i64_0 = __t18;
                    s_i64_1 = l3;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i64_0 = __t19;
                    l13 = s_i64_0;
                } else {
                    s_i32_0 = l12;
                    s_i32_1 = l1;
                    s_i64_2 = l13;
                    s_i64_3 = l4;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_1 = __t20;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l12;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_0 = __t21;
                    l21 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l21;
                    return Ok(s_i32_0);
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = l12;
    s_i32_1 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
    vm.exit_call();
    let __t22 = __call_res?;
    s_i32_1 = __t22;
    l22 = s_i32_1;
    s_i32_1 = l22;
    s_i32_2 = l22;
    s_i32_3 = 16i32;
    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
    s_i32_1 = l22;
    s_i32_2 = 0i32;
    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
    s_i32_1 = l22;
    s_i32_2 = 0i32;
    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
    s_i32_1 = l22;
    s_i32_2 = 1i32;
    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
    s_i32_1 = l22;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l12;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t23 = __call_res?;
    s_i32_0 = __t23;
    l23 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l23;
    return Ok(s_i32_0);
    }

    pub fn f_b787d95b1a1d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l4 = s_i32_0;
            s_i32_0 = l4;
            s_i32_1 = l4;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l4;
            l5 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l5;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l6 = s_i64_0;
    s_i64_0 = l3;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i64_0 = __t1;
    s_i64_1 = l6;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i64_0 = __t2;
    l7 = s_i64_0;
    s_i32_0 = l1;
    l8 = s_i32_0;
    s_i32_0 = l8;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = l8;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l10 = s_i32_0;
    s_i32_0 = 0i32;
    l11 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i32_0 = l9;
            s_i32_1 = l11;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l12 = s_i32_0;
            'blk_4: {
                s_i64_0 = l7;
                s_i32_1 = l12;
                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                vm.exit_call();
                let __t3 = __call_res?;
                s_i64_0 = __t3;
                l7 = s_i64_0;
            }
            s_i32_0 = l11;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l11 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i64_0 = l7;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l13 = s_i32_0;
    s_i64_0 = 0i64;
    l14 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l14;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i64_0 = l14;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l13;
                    s_i32_1 = l0;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
            s_i32_0 = l13;
            s_i32_1 = l1;
            s_i64_2 = l14;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_1, s_i64_2, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_1 = __t5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l14;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i64_0 = __t6;
            l14 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = l13;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l15 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l15;
    return Ok(s_i32_0);
    }

    pub fn f_0e6cdc8eb41a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 647i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 1928i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l2 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l2;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 256i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 260i32;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 263i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 268i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l3 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l3;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 275i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 276i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 279i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l0;
                            s_i32_1 = 280i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 307i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 310i32;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 312i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 316i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l5 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l5;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 514i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 515i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 540i32;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 541i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 559i32;
                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i32_1 = 560i32;
                            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 565i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 584i32;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 585i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 610i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l7 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 616i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 638i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    l8 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l8;
    return Ok(s_i32_0);
    }

    pub fn f_bb56cba58af5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 199i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 203i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 207i32;
                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i32_1 = 212i32;
                            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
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
            s_i32_0 = 1i32;
            l2 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l2;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 214i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 215i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 1424i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l0;
                            s_i32_1 = 1425i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l0;
                                    s_i32_1 = 1426i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_1a47511cc6ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 517i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 518i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 584i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l2 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l2;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 586i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 610i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 646i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_6c707973bead(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 2512i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2546i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 2580i32;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 2585i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 2616i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
        }
    }
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_90b615be7074(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 2221i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2238i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l3 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l3;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 2456i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2459i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 2549i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2572i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l5 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l5;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 2609i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2615i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l6 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 2674i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2679i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 264i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 640i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l8 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l8;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l1;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 260i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l9 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l9;
    return Ok(s_i32_0);
    }

    pub fn f_f30e3c8e921c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = 211i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l0;
            s_i32_1 = 212i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = 345i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l0;
                            s_i32_1 = 484i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l3 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l3;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 199i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l4;
    return Ok(s_i32_0);
    }

    pub fn f_e4ff34266085(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = 65i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 90i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 32i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            l3 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l1;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = 65i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l4;
            s_i32_1 = 90i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l4;
            s_i32_1 = 32i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
            l4 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = l4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l5 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l5;
    return Ok(s_i32_0);
    }

    pub fn f_ce612092e7b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = 195i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l2;
            s_i32_1 = 127i32;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = l2;
                    s_i32_1 = 190i32;
                    s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l3;
    return Ok(s_i32_0);
    }

    pub fn f_b26a1276fa14(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i64_1 = l1;
    s_i64_2 = 0i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l4 = s_i64_0;
            s_i32_0 = l3;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 16u32)?;
            l5 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i64_1 = l4;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l6;
            s_i64_1 = l5;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l8 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i64_0 = __t2;
    l9 = s_i64_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l9;
            s_i64_1 = l8;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l9;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i32_0 = __t3;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    s_i32_1 = 204i32;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i64_0 = l9;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i64_0 = __t5;
            l9 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i64_0 = l9;
    s_i64_1 = l8;
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i64_0 = l9;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i64_0 = __t6;
        } else {
            s_i64_0 = l8;
        }
    }
    l10 = s_i64_0;
    s_i64_0 = l10;
    l11 = s_i64_0;
    s_i64_0 = 21i64;
    l12 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i64_1 = l11;
    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
    s_i32_0 = l13;
    s_i64_1 = l12;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l13;
    l14 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l14;
    return Ok(s_i32_0);
    }

    pub fn f_4c706174ae85(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = 0i64;
    l3 = s_i64_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l3;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l5 = s_i32_0;
            s_i32_0 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = l3;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t2 = __call_res?;
                    s_i64_0 = __t2;
                    l7 = s_i64_0;
                    s_i64_0 = l7;
                    s_i64_1 = l2;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l4;
                            s_i32_1 = l5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_1, host);
                            vm.exit_call();
                            let __t3 = __call_res?;
                            s_i64_1 = __t3;
                            s_i32_2 = l0;
                            s_i64_3 = l7;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_2, s_i64_3, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i32_2 = __t4;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_2, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i64_2 = __t5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i64_1 = __t6;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i64_0 = __t7;
                            l4 = s_i64_0;
                            s_i64_0 = l3;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i64_0 = __t8;
                            l3 = s_i64_0;
                        } else {
                            s_i64_0 = l4;
                            s_i32_1 = l5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_1, host);
                            vm.exit_call();
                            let __t9 = __call_res?;
                            s_i64_1 = __t9;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i64_0 = __t10;
                            l4 = s_i64_0;
                            s_i64_0 = l2;
                            l3 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_0 = l6;
                    s_i32_1 = 203i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l3;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            l8 = s_i32_0;
                            s_i32_0 = l8;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                            l3 = s_i64_0;
                            s_i64_0 = l4;
                            s_i32_1 = l8;
                            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i64_0 = __t12;
                            l4 = s_i64_0;
                        } else {
                            s_i64_0 = l4;
                            s_i32_1 = l5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_1, host);
                            vm.exit_call();
                            let __t13 = __call_res?;
                            s_i64_1 = __t13;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t14 = __call_res?;
                            s_i64_0 = __t14;
                            l4 = s_i64_0;
                            s_i64_0 = l3;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i64_0 = __t15;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = l4;
    l9 = s_i64_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i64_0 = l9;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_60ab44a09dcc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = l4;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i64_0 = __t3;
                    l7 = s_i64_0;
                    s_i64_0 = l7;
                    s_i64_1 = l2;
                    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l8 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i32_0 = __t4;
                            l9 = s_i32_0;
                            s_i32_0 = l9;
                            s_i32_1 = l9;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l9;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l9;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l9;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l9;
                            l10 = s_i32_0;
                            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                            l11 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i32_0 = __t5;
                            l12 = s_i32_0;
                            s_i32_0 = l12;
                            s_i32_1 = l8;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l12;
                            s_i32_1 = l10;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l12;
                            s_i32_1 = l11;
                            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l12;
                            l13 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l13;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l3;
                    s_i32_1 = l5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l3;
                    s_i32_1 = l0;
                    s_i64_2 = l7;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_1, s_i64_2, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_1 = __t6;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l4;
                    s_i64_1 = 2i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i64_0 = __t7;
                    l4 = s_i64_0;
                } else {
                    s_i32_0 = l6;
                    s_i32_1 = 203i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l4;
                            s_i64_2 = 0i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, s_i32_0, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            l14 = s_i32_0;
                            s_i32_0 = l14;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l15 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t9 = __call_res?;
                                    s_i32_0 = __t9;
                                    l16 = s_i32_0;
                                    s_i32_0 = l16;
                                    s_i32_1 = l16;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l16;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l16;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l16;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l16;
                                    l17 = s_i32_0;
                                    s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                                    l18 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t10 = __call_res?;
                                    s_i32_0 = __t10;
                                    l19 = s_i32_0;
                                    s_i32_0 = l19;
                                    s_i32_1 = l15;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l19;
                                    s_i32_1 = l17;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l19;
                                    s_i32_1 = l18;
                                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l19;
                                    l20 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l20;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l14;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l21 = s_i64_0;
                            s_i32_0 = l3;
                            s_i32_1 = l0;
                            s_i64_2 = l4;
                            s_i64_3 = l21;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_1, s_i64_2, s_i64_3, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_1 = __t11;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l21;
                            l4 = s_i64_0;
                        } else {
                            s_i32_0 = l6;
                            s_i32_1 = 204i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l22 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t12 = __call_res?;
                                    s_i32_0 = __t12;
                                    l23 = s_i32_0;
                                    s_i32_0 = l23;
                                    s_i32_1 = l23;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l23;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l23;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l23;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l23;
                                    l24 = s_i32_0;
                                    s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t13 = __call_res?;
                                    s_i32_0 = __t13;
                                    l26 = s_i32_0;
                                    s_i32_0 = l26;
                                    s_i32_1 = l22;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    s_i32_1 = l24;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    s_i32_1 = l25;
                                    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    l27 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l27;
                                    return Ok(s_i32_0);
                                } else {
                                    s_i32_0 = l3;
                                    s_i32_1 = l5;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l4;
                                    s_i64_1 = 1i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t14 = __call_res?;
                                    s_i64_0 = __t14;
                                    l4 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = 1i32;
    l28 = s_i32_0;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    l29 = s_i32_0;
    s_i32_0 = 0i32;
    l30 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_0 = __t16;
    l31 = s_i32_0;
    s_i32_0 = l31;
    s_i32_1 = l28;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l31;
    s_i32_1 = l29;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l31;
    s_i32_1 = l30;
    ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l31;
    l32 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l32;
    return Ok(s_i32_0);
    }

    pub fn f_cd75cebde678(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = l4;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i64_0 = __t3;
                    l7 = s_i64_0;
                    s_i64_0 = l7;
                    s_i64_1 = l2;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l3;
                            s_i32_1 = l5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l3;
                            s_i32_1 = l0;
                            s_i64_2 = l7;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_1, s_i64_2, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i32_1 = __t4;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l4;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i64_0 = __t5;
                            l4 = s_i64_0;
                        } else {
                            s_i32_0 = l3;
                            s_i32_1 = 255i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_1 = __t6;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l3;
                            s_i32_1 = l5;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l4;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i64_0 = __t7;
                            l4 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_0 = l6;
                    s_i32_1 = 203i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l4;
                            s_i64_2 = 0i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, s_i32_0, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            l8 = s_i32_0;
                            s_i32_0 = l8;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l8;
                                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                                    l9 = s_i64_0;
                                    s_i32_0 = l3;
                                    s_i32_1 = l0;
                                    s_i64_2 = l4;
                                    s_i64_3 = l9;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_1, s_i64_2, s_i64_3, host);
                                    vm.exit_call();
                                    let __t9 = __call_res?;
                                    s_i32_1 = __t9;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l9;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_0 = l3;
                                    s_i32_1 = 255i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host);
                                    vm.exit_call();
                                    let __t10 = __call_res?;
                                    s_i32_1 = __t10;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i32_0 = l3;
                                    s_i32_1 = l5;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l4;
                                    s_i64_1 = 1i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t11 = __call_res?;
                                    s_i64_0 = __t11;
                                    l4 = s_i64_0;
                                }
                            }
                        } else {
                            s_i32_0 = l6;
                            s_i32_1 = 204i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l3;
                                    s_i32_1 = 255i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host);
                                    vm.exit_call();
                                    let __t12 = __call_res?;
                                    s_i32_1 = __t12;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i32_0 = l3;
                                    s_i32_1 = l5;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l4;
                                    s_i64_1 = 1i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t13 = __call_res?;
                                    s_i64_0 = __t13;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_0 = l3;
                                    s_i32_1 = l5;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l4;
                                    s_i64_1 = 1i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t14 = __call_res?;
                                    s_i64_0 = __t14;
                                    l4 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

    pub fn f_f1cb8ab452e7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l2 = s_i64_0;
    s_i64_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l4;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l5 = s_i32_0;
            s_i32_0 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = l4;
                    s_i64_1 = 2i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i64_0 = __t3;
                    s_i64_1 = l2;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l4;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i64_0 = __t4;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l7 = s_i64_0;
                    s_i32_0 = l3;
                    s_i32_1 = l0;
                    s_i64_2 = l4;
                    s_i64_3 = l7;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_1 = __t5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l7;
                    l4 = s_i64_0;
                } else {
                    s_i32_0 = l6;
                    s_i32_1 = 203i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l4;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_0 = __t6;
                            l8 = s_i32_0;
                            s_i32_0 = l8;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                            l9 = s_i64_0;
                            s_i32_0 = l3;
                            s_i32_1 = l0;
                            s_i64_2 = l4;
                            s_i64_3 = l9;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, s_i32_1, s_i64_2, s_i64_3, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_1 = __t7;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l9;
                            l4 = s_i64_0;
                        } else {
                            s_i32_0 = l3;
                            s_i32_1 = l5;
                            l10 = s_i32_1;
                            s_i32_1 = 20i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_1 = __t8;
                            l11 = s_i32_1;
                            s_i32_1 = l11;
                            s_i32_2 = l11;
                            s_i32_3 = 16i32;
                            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                            s_i32_1 = l11;
                            s_i32_2 = 1i32;
                            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                            s_i32_1 = l11;
                            s_i32_2 = 1i32;
                            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                            s_i32_1 = l11;
                            s_i32_2 = 1i32;
                            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                            s_i32_1 = l11;
                            s_i32_2 = l10;
                            ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
                            s_i32_1 = l11;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l4;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t9 = __call_res?;
                            s_i64_0 = __t9;
                            l4 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l12 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l12;
    return Ok(s_i32_0);
    }

    pub fn f_3415c1046714(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l3 = s_i32_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    s_i64_0 = l1;
    l5 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l5;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i64_0 = l4;
            s_i32_1 = l0;
            s_i64_2 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_1, s_i64_2, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_1 = __t0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i64_0 = __t1;
            l4 = s_i64_0;
            s_i64_0 = l5;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_0 = __t2;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = l4;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l6 = s_i32_0;
    s_i64_0 = l1;
    l7 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l7;
            s_i64_1 = l2;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l6;
            s_i32_1 = l0;
            s_i64_2 = l7;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_1, s_i64_2, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_1 = __t4;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l7;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i64_0 = __t5;
            l7 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = l6;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l8 = s_i32_0;
    s_i32_0 = l3;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l8;
    return Ok(s_i32_0);
    }

    pub fn f_0a58c633a028(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l4 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l5 = s_i64_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l6 = s_i64_0;
    s_i64_0 = l5;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l4;
            l7 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l7;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = 4i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l8 = s_i32_0;
    s_i64_0 = 0i64;
    l9 = s_i64_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l9;
            s_i64_1 = l6;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i64_0 = l6;
            s_i64_1 = l9;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i64_0 = __t3;
            l10 = s_i64_0;
            s_i64_0 = l10;
            s_i64_1 = l5;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l8;
                    s_i32_1 = l4;
                    s_i64_2 = l9;
                    s_i64_3 = l6;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_1 = __t4;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    l11 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l11;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i64_0 = l10;
            s_i64_1 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i64_0 = __t6;
            l12 = s_i64_0;
            s_i32_0 = 0i32;
            l13 = s_i32_0;
            s_i64_0 = 0i64;
            l14 = s_i64_0;
            s_i64_0 = 0i64;
            l15 = s_i64_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l13;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l15;
                            s_i64_1 = l12;
                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_5;
                    }
                    s_i64_0 = l9;
                    s_i64_1 = l15;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i64_0 = __t7;
                    l16 = s_i64_0;
                    s_i32_0 = l4;
                    s_i64_1 = l16;
                    s_i64_2 = l16;
                    s_i64_3 = l5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i64_2 = __t8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    s_i32_1 = l3;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l13 = s_i32_0;
                            s_i64_0 = l15;
                            l14 = s_i64_0;
                        } else {
                            s_i64_0 = l15;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i64_0 = __t11;
                            l15 = s_i64_0;
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_0 = l13;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = l8;
                    s_i32_1 = l4;
                    s_i64_2 = l9;
                    s_i64_3 = l9;
                    s_i64_4 = l14;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_3, s_i64_4, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i64_3 = __t12;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_1 = __t13;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = l14;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i64_0 = __t14;
                    s_i64_1 = l5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i64_0 = __t15;
                    l9 = s_i64_0;
                } else {
                    s_i32_0 = l8;
                    s_i32_1 = l4;
                    s_i64_2 = l9;
                    s_i64_3 = l6;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, s_i64_3, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_1 = __t16;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l8;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l17 = s_i32_0;
                    s_i32_0 = l2;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l17;
                    return Ok(s_i32_0);
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = l8;
    s_i32_1 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_1 = __t18;
    l18 = s_i32_1;
    s_i32_1 = l18;
    s_i32_2 = l18;
    s_i32_3 = 16i32;
    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
    s_i32_1 = l18;
    s_i32_2 = 0i32;
    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
    s_i32_1 = l18;
    s_i32_2 = 0i32;
    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
    s_i32_1 = l18;
    s_i32_2 = 1i32;
    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
    s_i32_1 = l18;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l8;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i32_0 = __t19;
    l19 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l19;
    return Ok(s_i32_0);
    }

    pub fn f_fd7a65c8397a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    pub fn f_b292776cb3c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l5 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l6;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
            l8 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
            l10 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l10;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l4;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l11 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l11;
    let __t5 = s_i32_0;
    return dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, __t5, host);
    }

    pub fn f_e52379c51846(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_11c68ae049da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l3 = s_i32_0;
    s_i64_0 = l2;
    s_i64_1 = 16i64;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l4 = s_i32_0;
            s_i64_0 = 0i64;
            l5 = s_i64_0;
            s_i64_0 = 0i64;
            l6 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i64_1 = l5;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l7;
            s_i64_1 = l6;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l8;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l9 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i64_0 = __t1;
    l10 = s_i64_0;
    s_i64_0 = 0i64;
    l11 = s_i64_0;
    s_i32_0 = 0i32;
    l12 = s_i32_0;
    s_i64_0 = 0i64;
    l13 = s_i64_0;
    s_i64_0 = 0i64;
    l14 = s_i64_0;
    s_i32_0 = 0i32;
    l15 = s_i32_0;
    s_i32_0 = 0i32;
    l16 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l16;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = l10;
                    s_i64_1 = l9;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i32_0 = l0;
            s_i64_1 = l10;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l17 = s_i32_0;
            s_i32_0 = l17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l18 = s_i32_0;
            s_i32_0 = l18;
            s_i32_1 = 204i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i64_0 = __t4;
                    l10 = s_i64_0;
                    s_i32_0 = 1i32;
                    l16 = s_i32_0;
                } else {
                    s_i32_0 = l15;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l18;
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l10;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i64_0 = __t5;
                            l19 = s_i64_0;
                            s_i64_0 = l19;
                            s_i64_1 = l9;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l20 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    l21 = s_i64_0;
                                    s_i64_0 = 0i64;
                                    l22 = s_i64_0;
                                    s_i32_0 = 24i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t6 = __call_res?;
                                    s_i32_0 = __t6;
                                    l23 = s_i32_0;
                                    s_i32_0 = l23;
                                    s_i32_1 = l20;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l23;
                                    s_i64_1 = l21;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l23;
                                    s_i64_1 = l22;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l23;
                                    l24 = s_i32_0;
                                    s_i32_0 = l3;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l24;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i64_0 = l11;
                            s_i32_1 = l17;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_1, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i64_1 = __t7;
                            s_i32_2 = l0;
                            s_i64_3 = l19;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_2, s_i64_3, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_2 = __t8;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_2, host);
                            vm.exit_call();
                            let __t9 = __call_res?;
                            s_i64_2 = __t9;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i64_1 = __t10;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i64_0 = __t11;
                            l11 = s_i64_0;
                            s_i32_0 = 1i32;
                            l12 = s_i32_0;
                            s_i64_0 = l10;
                            s_i64_1 = 2i64;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i64_0 = __t12;
                            l10 = s_i64_0;
                        } else {
                            s_i32_0 = l15;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l18;
                                    s_i32_1 = 203i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l0;
                                    s_i64_1 = l10;
                                    s_i64_2 = l2;
                                    s_i64_3 = 1i64;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_2, s_i64_3, host);
                                    vm.exit_call();
                                    let __t13 = __call_res?;
                                    s_i64_2 = __t13;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_11c68ae049da(vm, dispatch, g_map, c_map, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t14 = __call_res?;
                                    s_i32_0 = __t14;
                                    l25 = s_i32_0;
                                    s_i32_0 = l25;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 0i32;
                                            l26 = s_i32_0;
                                            s_i64_0 = 0i64;
                                            l27 = s_i64_0;
                                            s_i64_0 = 0i64;
                                            l28 = s_i64_0;
                                            s_i32_0 = 24i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t15 = __call_res?;
                                            s_i32_0 = __t15;
                                            l29 = s_i32_0;
                                            s_i32_0 = l29;
                                            s_i32_1 = l26;
                                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                            s_i32_0 = l29;
                                            s_i64_1 = l27;
                                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                            s_i32_0 = l29;
                                            s_i64_1 = l28;
                                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                            s_i32_0 = l29;
                                            l30 = s_i32_0;
                                            s_i32_0 = l3;
                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                            s_i32_0 = l30;
                                            return Ok(s_i32_0);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = l25;
                                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                                    l31 = s_i64_0;
                                    s_i64_0 = l10;
                                    l32 = s_i64_0;
                                    'blk_12: {
                                        'blk_13: loop {
                                            vm.deduct_1(host)?;
                                            s_i64_0 = l32;
                                            s_i64_1 = l31;
                                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                            if s_i32_0 != 0 {
                                                break 'blk_12;
                                            }
                                            s_i64_0 = l11;
                                            s_i32_1 = l0;
                                            s_i64_2 = l32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_1, s_i64_2, host);
                                            vm.exit_call();
                                            let __t16 = __call_res?;
                                            s_i32_1 = __t16;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_1, host);
                                            vm.exit_call();
                                            let __t17 = __call_res?;
                                            s_i64_1 = __t17;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                            vm.exit_call();
                                            let __t18 = __call_res?;
                                            s_i64_0 = __t18;
                                            l11 = s_i64_0;
                                            s_i64_0 = l32;
                                            s_i64_1 = 1i64;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                            vm.exit_call();
                                            let __t19 = __call_res?;
                                            s_i64_0 = __t19;
                                            l32 = s_i64_0;
                                            continue 'blk_13;
                                            break 'blk_13;
                                        }
                                    }
                                    s_i32_0 = 1i32;
                                    l12 = s_i32_0;
                                    s_i64_0 = l31;
                                    l10 = s_i64_0;
                                } else {
                                    s_i32_0 = l17;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t20 = __call_res?;
                                    s_i32_0 = __t20;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                            l15 = s_i32_0;
                                            s_i32_0 = l18;
                                            s_i32_1 = 195i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = l14;
                                                    s_i64_1 = 1i64;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                                    vm.exit_call();
                                                    let __t21 = __call_res?;
                                                    s_i64_0 = __t21;
                                                    l14 = s_i64_0;
                                                } else {
                                                    s_i64_0 = l14;
                                                    s_i64_1 = 0i64;
                                                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 0i32;
                                                            l33 = s_i32_0;
                                                            s_i64_0 = 0i64;
                                                            l34 = s_i64_0;
                                                            s_i64_0 = 0i64;
                                                            l35 = s_i64_0;
                                                            s_i32_0 = 24i32;
                                                            vm.enter_call()?;
                                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                            vm.exit_call();
                                                            let __t22 = __call_res?;
                                                            s_i32_0 = __t22;
                                                            l36 = s_i32_0;
                                                            s_i32_0 = l36;
                                                            s_i32_1 = l33;
                                                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                            s_i32_0 = l36;
                                                            s_i64_1 = l34;
                                                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                                            s_i32_0 = l36;
                                                            s_i64_1 = l35;
                                                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                                            s_i32_0 = l36;
                                                            l37 = s_i32_0;
                                                            s_i32_0 = l3;
                                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                                            s_i32_0 = l37;
                                                            return Ok(s_i32_0);
                                                        } else {
                                                        }
                                                    }
                                                }
                                            }
                                            s_i64_0 = l13;
                                            s_i64_1 = 1i64;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                            vm.exit_call();
                                            let __t23 = __call_res?;
                                            s_i64_0 = __t23;
                                            l13 = s_i64_0;
                                            s_i64_0 = l10;
                                            s_i64_1 = 1i64;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                            vm.exit_call();
                                            let __t24 = __call_res?;
                                            s_i64_0 = __t24;
                                            l10 = s_i64_0;
                                        } else {
                                            s_i32_0 = l15;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 0i32;
                                                    l38 = s_i32_0;
                                                    s_i64_0 = 0i64;
                                                    l39 = s_i64_0;
                                                    s_i64_0 = 0i64;
                                                    l40 = s_i64_0;
                                                    s_i32_0 = 24i32;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t25 = __call_res?;
                                                    s_i32_0 = __t25;
                                                    l41 = s_i32_0;
                                                    s_i32_0 = l41;
                                                    s_i32_1 = l38;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l41;
                                                    s_i64_1 = l39;
                                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                                    s_i32_0 = l41;
                                                    s_i64_1 = l40;
                                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                                    s_i32_0 = l41;
                                                    l42 = s_i32_0;
                                                    s_i32_0 = l3;
                                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                                    s_i32_0 = l42;
                                                    return Ok(s_i32_0);
                                                } else {
                                                    s_i64_0 = l11;
                                                    s_i32_1 = l17;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_1, host);
                                                    vm.exit_call();
                                                    let __t26 = __call_res?;
                                                    s_i64_1 = __t26;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                                    vm.exit_call();
                                                    let __t27 = __call_res?;
                                                    s_i64_0 = __t27;
                                                    l11 = s_i64_0;
                                                    s_i32_0 = 1i32;
                                                    l12 = s_i32_0;
                                                    s_i64_0 = l10;
                                                    s_i64_1 = 1i64;
                                                    vm.enter_call()?;
                                                    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
                                                    vm.exit_call();
                                                    let __t28 = __call_res?;
                                                    s_i64_0 = __t28;
                                                    l10 = s_i64_0;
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
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = l16;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l43 = s_i32_0;
            s_i64_0 = 0i64;
            l44 = s_i64_0;
            s_i64_0 = 0i64;
            l45 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_0 = __t29;
            l46 = s_i32_0;
            s_i32_0 = l46;
            s_i32_1 = l43;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l46;
            s_i64_1 = l44;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l46;
            s_i64_1 = l45;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l46;
            l47 = s_i32_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l47;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l13;
    s_i64_1 = 3i64;
    s_i64_0 = ops::i64_and(s_i64_0, s_i64_1);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l48 = s_i32_0;
            s_i64_0 = 0i64;
            l49 = s_i64_0;
            s_i64_0 = 0i64;
            l50 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            l51 = s_i32_0;
            s_i32_0 = l51;
            s_i32_1 = l48;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l51;
            s_i64_1 = l49;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l51;
            s_i64_1 = l50;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l51;
            l52 = s_i32_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l52;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l14;
    s_i64_1 = 2i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l53 = s_i32_0;
            s_i64_0 = 0i64;
            l54 = s_i64_0;
            s_i64_0 = 0i64;
            l55 = s_i64_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_0 = __t31;
            l56 = s_i32_0;
            s_i32_0 = l56;
            s_i32_1 = l53;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l56;
            s_i64_1 = l54;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l56;
            s_i64_1 = l55;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l56;
            l57 = s_i32_0;
            s_i32_0 = l3;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l57;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l13;
    s_i32_1 = 2i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 7usize, s_i64_0, s_i32_1, host);
    vm.exit_call();
    let __t32 = __call_res?;
    s_i64_0 = __t32;
    s_i64_1 = 3i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t33 = __call_res?;
    s_i64_0 = __t33;
    s_i64_1 = l14;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i64_0 = __t34;
    l58 = s_i64_0;
    s_i32_0 = l12;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i64_0 = 37i64;
            s_i64_1 = l11;
            s_i64_2 = l58;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, s_i64_2, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i64_1 = __t35;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i64_0 = __t36;
        } else {
            s_i64_0 = 21i64;
            s_i64_1 = l58;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i64_0 = __t37;
        }
    }
    l59 = s_i64_0;
    s_i32_0 = 1i32;
    l60 = s_i32_0;
    s_i64_0 = l10;
    l61 = s_i64_0;
    s_i64_0 = l59;
    l62 = s_i64_0;
    s_i32_0 = 24i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t38 = __call_res?;
    s_i32_0 = __t38;
    l63 = s_i32_0;
    s_i32_0 = l63;
    s_i32_1 = l60;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l63;
    s_i64_1 = l61;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l63;
    s_i64_1 = l62;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l63;
    l64 = s_i32_0;
    s_i32_0 = l3;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l64;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_9c3b71e4eeb1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i64_1 = 1114111i64;
    l3 = s_i64_1;
    s_i64_1 = 0i64;
    l4 = s_i64_1;
    s_i32_1 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_1 = __t1;
    l5 = s_i32_1;
    s_i32_1 = l5;
    s_i64_2 = l3;
    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
    s_i32_1 = l5;
    s_i64_2 = l4;
    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
    s_i32_1 = l5;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l6 = s_i32_0;
            s_i32_0 = l2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = l7;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                } else {
                    s_i32_0 = l8;
                }
            }
            l9 = s_i32_0;
            s_i32_0 = 0i32;
            l10 = s_i32_0;
            s_i32_0 = 0i32;
            l11 = s_i32_0;
            s_i32_0 = 4i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            l13 = s_i32_0;
            s_i64_0 = 0i64;
            l14 = s_i64_0;
            s_i64_0 = 0i64;
            l15 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l16 = s_i32_0;
            s_i32_0 = l16;
            s_i64_1 = l14;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l16;
            s_i64_1 = l15;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l16;
            l17 = s_i32_0;
            s_i32_0 = 20i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l18 = s_i32_0;
            s_i32_0 = l18;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l10;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l17;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l18;
        } else {
            s_i32_0 = l2;
            s_i64_1 = 2228223i64;
            l19 = s_i64_1;
            s_i64_1 = 0i64;
            l20 = s_i64_1;
            s_i32_1 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_1 = __t7;
            l21 = s_i32_1;
            s_i32_1 = l21;
            s_i64_2 = l19;
            ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
            s_i32_1 = l21;
            s_i64_2 = l20;
            ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
            s_i32_1 = l21;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l2;
                    s_i64_1 = 1114112i64;
                    l22 = s_i64_1;
                    s_i64_1 = 0i64;
                    l23 = s_i64_1;
                    s_i32_1 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_1 = __t9;
                    l24 = s_i32_1;
                    s_i32_1 = l24;
                    s_i64_2 = l22;
                    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                    s_i32_1 = l24;
                    s_i64_2 = l23;
                    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                    s_i32_1 = l24;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    l25 = s_i32_0;
                    s_i32_0 = 1i32;
                    l26 = s_i32_0;
                    s_i32_0 = 0i32;
                    l27 = s_i32_0;
                    s_i32_0 = l25;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_0 = __t11;
                    l28 = s_i32_0;
                    s_i32_0 = 0i32;
                    l29 = s_i32_0;
                    s_i32_0 = l28;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l28;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        } else {
                            s_i32_0 = l29;
                        }
                    }
                    l30 = s_i32_0;
                    s_i32_0 = 0i32;
                    l31 = s_i32_0;
                    s_i32_0 = 4i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    l32 = s_i32_0;
                    s_i32_0 = l32;
                    s_i32_1 = l31;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l32;
                    l33 = s_i32_0;
                    s_i64_0 = 0i64;
                    l34 = s_i64_0;
                    s_i64_0 = 0i64;
                    l35 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l36 = s_i32_0;
                    s_i32_0 = l36;
                    s_i64_1 = l34;
                    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                    s_i32_0 = l36;
                    s_i64_1 = l35;
                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                    s_i32_0 = l36;
                    l37 = s_i32_0;
                    s_i32_0 = 20i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_1 = l26;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l27;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l30;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l33;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l37;
                    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                    s_i32_0 = l38;
                } else {
                    s_i32_0 = l2;
                    s_i64_1 = 3342335i64;
                    l39 = s_i64_1;
                    s_i64_1 = 0i64;
                    l40 = s_i64_1;
                    s_i32_1 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_1 = __t15;
                    l41 = s_i32_1;
                    s_i32_1 = l41;
                    s_i64_2 = l39;
                    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                    s_i32_1 = l41;
                    s_i64_2 = l40;
                    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                    s_i32_1 = l41;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l2;
                            s_i64_1 = 2228224i64;
                            l42 = s_i64_1;
                            s_i64_1 = 0i64;
                            l43 = s_i64_1;
                            s_i32_1 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
                            vm.exit_call();
                            let __t17 = __call_res?;
                            s_i32_1 = __t17;
                            l44 = s_i32_1;
                            s_i32_1 = l44;
                            s_i64_2 = l42;
                            ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                            s_i32_1 = l44;
                            s_i64_2 = l43;
                            ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                            s_i32_1 = l44;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t18 = __call_res?;
                            s_i32_0 = __t18;
                            l45 = s_i32_0;
                            s_i32_0 = 2i32;
                            l46 = s_i32_0;
                            s_i32_0 = 0i32;
                            l47 = s_i32_0;
                            s_i32_0 = 0i32;
                            l48 = s_i32_0;
                            s_i32_0 = l45;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                            vm.exit_call();
                            let __t19 = __call_res?;
                            s_i32_0 = __t19;
                            l49 = s_i32_0;
                            s_i32_0 = 0i32;
                            l50 = s_i32_0;
                            s_i32_0 = l49;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l49;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                } else {
                                    s_i32_0 = l50;
                                }
                            }
                            l51 = s_i32_0;
                            s_i32_0 = 4i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t20 = __call_res?;
                            s_i32_0 = __t20;
                            l52 = s_i32_0;
                            s_i32_0 = l52;
                            s_i32_1 = l51;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l52;
                            l53 = s_i32_0;
                            s_i64_0 = 0i64;
                            l54 = s_i64_0;
                            s_i64_0 = 0i64;
                            l55 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t21 = __call_res?;
                            s_i32_0 = __t21;
                            l56 = s_i32_0;
                            s_i32_0 = l56;
                            s_i64_1 = l54;
                            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                            s_i32_0 = l56;
                            s_i64_1 = l55;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l56;
                            l57 = s_i32_0;
                            s_i32_0 = 20i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i32_0 = __t22;
                            l58 = s_i32_0;
                            s_i32_0 = l58;
                            s_i32_1 = l46;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l58;
                            s_i32_1 = l47;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l58;
                            s_i32_1 = l48;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l58;
                            s_i32_1 = l53;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l58;
                            s_i32_1 = l57;
                            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                            s_i32_0 = l58;
                        } else {
                            s_i32_0 = 3i32;
                            l59 = s_i32_0;
                            s_i32_0 = 0i32;
                            l60 = s_i32_0;
                            s_i32_0 = 0i32;
                            l61 = s_i32_0;
                            s_i32_0 = 0i32;
                            l62 = s_i32_0;
                            s_i32_0 = 4i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t23 = __call_res?;
                            s_i32_0 = __t23;
                            l63 = s_i32_0;
                            s_i32_0 = l63;
                            s_i32_1 = l62;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l63;
                            l64 = s_i32_0;
                            s_i32_0 = l2;
                            l65 = s_i32_0;
                            s_i32_0 = 20i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t24 = __call_res?;
                            s_i32_0 = __t24;
                            l66 = s_i32_0;
                            s_i32_0 = l66;
                            s_i32_1 = l59;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l66;
                            s_i32_1 = l60;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l66;
                            s_i32_1 = l61;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l66;
                            s_i32_1 = l64;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l66;
                            s_i32_1 = l65;
                            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                            s_i32_0 = l66;
                        }
                    }
                }
            }
        }
    }
    l67 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l67;
    return Ok(s_i32_0);
    }

    pub fn f_52c26ab2d183(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i64_0 = 1114111i64;
    l3 = s_i64_0;
    s_i64_0 = 0i64;
    l4 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l5 = s_i32_0;
    s_i32_0 = l5;
    s_i64_1 = l3;
    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
    s_i32_0 = l5;
    s_i64_1 = l4;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l5;
    l6 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l2;
    s_i32_1 = l6;
    let __t2 = s_i32_0;
    let __t3 = s_i32_1;
    return dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, __t2, __t3, host);
    }

    pub fn f_c0300b1101da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l3;
            l5 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = 0i32;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 8i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l10;
    return Ok(s_i32_0);
    }

}

