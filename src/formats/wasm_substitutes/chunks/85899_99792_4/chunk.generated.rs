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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_4`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_6fd970fde795(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i64_6: i64 = 0i64;
    let mut s_i64_7: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i64_1 = 32i64;
            l3 = s_i64_1;
            s_i64_1 = 0i64;
            l4 = s_i64_1;
            s_i32_1 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_1 = __t2;
            l5 = s_i32_1;
            s_i32_1 = l5;
            s_i64_2 = l3;
            ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
            s_i32_1 = l5;
            s_i64_2 = l4;
            ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
            s_i32_1 = l5;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = l2;
                    s_i64_1 = 126i64;
                    l6 = s_i64_1;
                    s_i64_1 = 0i64;
                    l7 = s_i64_1;
                    s_i32_1 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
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
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    l9 = s_i32_0;
                    s_i32_0 = 1i32;
                    l10 = s_i32_0;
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
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i32_0 = __t7;
                    l14 = s_i32_0;
                    s_i32_0 = l14;
                    s_i32_1 = l9;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l14;
                    s_i32_1 = l10;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l14;
                    s_i32_1 = l11;
                    ops::i32_store8(vm, 0, s_i32_0, 5u32, s_i32_1)?;
                    s_i32_0 = l14;
                    s_i32_1 = l13;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l14;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l2;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    l16 = s_i32_0;
                    s_i32_0 = 1i32;
                    l17 = s_i32_0;
                    s_i32_0 = 1i32;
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
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    l21 = s_i32_0;
                    s_i32_0 = l21;
                    s_i32_1 = l16;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l21;
                    s_i32_1 = l17;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l21;
                    s_i32_1 = l18;
                    ops::i32_store8(vm, 0, s_i32_0, 5u32, s_i32_1)?;
                    s_i32_0 = l21;
                    s_i32_1 = l20;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l21;
                    l22 = s_i32_0;
                    s_i32_0 = l22;
                    return Ok(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 1i32;
    s_i64_2 = 1114698i64;
    l23 = s_i64_2;
    s_i64_2 = 0i64;
    l24 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_2 = __t11;
    l25 = s_i32_2;
    s_i32_2 = l25;
    s_i64_3 = l23;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l25;
    s_i64_3 = l24;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l25;
    s_i32_3 = 1i32;
    s_i32_4 = l1;
    s_i32_5 = 0i32;
    s_i64_6 = 1114112i64;
    l26 = s_i64_6;
    s_i64_6 = 0i64;
    l27 = s_i64_6;
    s_i32_6 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_6, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_6 = __t12;
    l28 = s_i32_6;
    s_i32_6 = l28;
    s_i64_7 = l26;
    ops::i64_store(vm, 0, s_i32_6, 0u32, s_i64_7)?;
    s_i32_6 = l28;
    s_i64_7 = l27;
    ops::i64_store(vm, 0, s_i32_6, 8u32, s_i64_7)?;
    s_i32_6 = l28;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_0 = __t13;
    l29 = s_i32_0;
    s_i32_0 = l29;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l30 = s_i32_0;
    s_i32_0 = l29;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l30;
            l31 = s_i32_0;
            s_i32_0 = 0i32;
            l32 = s_i32_0;
            s_i32_0 = 0i32;
            l33 = s_i32_0;
            s_i32_0 = l29;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
            l34 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            l35 = s_i32_0;
            s_i32_0 = l35;
            s_i32_1 = l31;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l35;
            s_i32_1 = l32;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l35;
            s_i32_1 = l33;
            ops::i32_store8(vm, 0, s_i32_0, 5u32, s_i32_1)?;
            s_i32_0 = l35;
            s_i32_1 = l34;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l35;
            l36 = s_i32_0;
            s_i32_0 = l36;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 0i32;
    l37 = s_i32_0;
    s_i32_0 = l29;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l38 = s_i32_0;
    s_i32_0 = l38;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l39 = s_i32_0;
    s_i32_0 = l38;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l40 = s_i32_0;
    s_i32_0 = 0i32;
    l41 = s_i32_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l41;
            s_i32_1 = l40;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_6;
            }
            s_i32_0 = l39;
            s_i32_1 = l41;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l42 = s_i32_0;
            'blk_8: {
                s_i32_0 = l42;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                vm.exit_call();
                let __t15 = __call_res?;
                s_i32_0 = __t15;
                l43 = s_i32_0;
                s_i32_0 = l43;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
                vm.exit_call();
                let __t16 = __call_res?;
                s_i32_0 = __t16;
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l30;
                        s_i32_1 = l43;
                        s_i64_2 = 1114695i64;
                        l44 = s_i64_2;
                        s_i64_2 = 0i64;
                        l45 = s_i64_2;
                        s_i32_2 = 16i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
                        vm.exit_call();
                        let __t17 = __call_res?;
                        s_i32_2 = __t17;
                        l46 = s_i32_2;
                        s_i32_2 = l46;
                        s_i64_3 = l44;
                        ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                        s_i32_2 = l46;
                        s_i64_3 = l45;
                        ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                        s_i32_2 = l46;
                        s_i32_3 = 1i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                        vm.exit_call();
                        let __t18 = __call_res?;
                        s_i32_0 = __t18;
                        l47 = s_i32_0;
                        s_i32_0 = l47;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l30 = s_i32_0;
                        s_i32_0 = l47;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l47;
                                l48 = s_i32_0;
                                s_i32_0 = l48;
                                return Ok(s_i32_0);
                            } else {
                            }
                        }
                        s_i32_0 = l47;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                        l49 = s_i32_0;
                        s_i32_0 = l49;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                        'blk_11: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l30;
                                s_i32_1 = l43;
                                s_i64_2 = 1114720i64;
                                l50 = s_i64_2;
                                s_i64_2 = 0i64;
                                l51 = s_i64_2;
                                s_i32_2 = 16i32;
                                vm.enter_call()?;
                                let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
                                vm.exit_call();
                                let __t19 = __call_res?;
                                s_i32_2 = __t19;
                                l52 = s_i32_2;
                                s_i32_2 = l52;
                                s_i64_3 = l50;
                                ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                                s_i32_2 = l52;
                                s_i64_3 = l51;
                                ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                                s_i32_2 = l52;
                                s_i32_3 = 1i32;
                                vm.enter_call()?;
                                let __call_res = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                                vm.exit_call();
                                let __t20 = __call_res?;
                                s_i32_0 = __t20;
                                l53 = s_i32_0;
                                s_i32_0 = l53;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                l30 = s_i32_0;
                                s_i32_0 = l53;
                                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i32_eqz(s_i32_0);
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = l53;
                                        l54 = s_i32_0;
                                        s_i32_0 = l54;
                                        return Ok(s_i32_0);
                                    } else {
                                    }
                                }
                                s_i32_0 = l53;
                                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                                l49 = s_i32_0;
                            } else {
                            }
                        }
                        s_i32_0 = l49;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                                l37 = s_i32_0;
                                s_i32_0 = l30;
                                s_i32_1 = l43;
                                vm.enter_call()?;
                                let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                                vm.exit_call();
                                let __t21 = __call_res?;
                                s_i32_0 = __t21;
                                l55 = s_i32_0;
                                s_i32_0 = l55;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                l30 = s_i32_0;
                                s_i32_0 = l55;
                                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i32_eqz(s_i32_0);
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = l55;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                                    }
                                }
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = l55;
                                        l56 = s_i32_0;
                                        s_i32_0 = l56;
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
            }
            s_i32_0 = l41;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l41 = s_i32_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = l30;
    l57 = s_i32_0;
    s_i32_0 = 1i32;
    l58 = s_i32_0;
    s_i32_0 = l37;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    l59 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t22 = __call_res?;
    s_i32_0 = __t22;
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
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t23 = __call_res?;
    s_i32_0 = __t23;
    l62 = s_i32_0;
    s_i32_0 = l62;
    s_i32_1 = l57;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l62;
    s_i32_1 = l58;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l62;
    s_i32_1 = l59;
    ops::i32_store8(vm, 0, s_i32_0, 5u32, s_i32_1)?;
    s_i32_0 = l62;
    vm.deduct_1(host)?;
    s_i32_1 = l61;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l62;
    l63 = s_i32_0;
    s_i32_0 = l63;
    return Ok(s_i32_0);
    }

}

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[166usize];
const FN_1_CALLEES: &[usize] = &[0usize, 24usize];
const FN_2_CALLEES: &[usize] = &[0usize, 166usize];
const FN_3_CALLEES: &[usize] = &[0usize, 166usize];
const FN_4_CALLEES: &[usize] = &[0usize, 166usize];
const FN_5_CALLEES: &[usize] = &[0usize, 166usize];
const FN_6_CALLEES: &[usize] = &[0usize, 34usize, 10usize];
const FN_7_GLOBALS: &[usize] = &[14usize];
const FN_7_CALLEES: &[usize] = &[0usize, 153usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize];
const FN_10_CALLEES: &[usize] = &[0usize, 154usize];
const FN_11_CALLEES: &[usize] = &[0usize, 154usize];
const FN_12_CALLEES: &[usize] = &[0usize, 25usize];
const FN_13_CALLEES: &[usize] = &[0usize, 153usize];
const FN_14_CALLEES: &[usize] = &[0usize, 166usize];
const FN_15_CALLEES: &[usize] = &[0usize, 166usize];
const FN_16_CALLEES: &[usize] = &[0usize, 166usize];
const FN_17_CALLEES: &[usize] = &[0usize, 13usize];
const FN_18_CALLEES: &[usize] = &[0usize, 13usize];
const FN_19_CALLEES: &[usize] = &[0usize, 13usize];
const FN_20_CALLEES: &[usize] = &[0usize];
const FN_21_CALLEES: &[usize] = &[0usize, 26usize];
const FN_22_CALLEES: &[usize] = &[0usize, 27usize];
const FN_23_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 166usize];
const FN_24_CALLEES: &[usize] = &[0usize, 153usize];
const FN_25_CALLEES: &[usize] = &[0usize, 154usize];
const FN_26_CALLEES: &[usize] = &[0usize, 26usize];
const FN_27_CALLEES: &[usize] = &[0usize, 32usize, 155usize, 33usize, 2usize];
const FN_28_CALLEES: &[usize] = &[0usize, 33usize, 155usize, 32usize, 2usize];
const FN_29_CALLEES: &[usize] = &[0usize, 28usize];
const FN_30_CALLEES: &[usize] = &[0usize, 29usize];
const FN_31_CALLEES: &[usize] = &[0usize, 30usize];
const FN_32_CALLEES: &[usize] = &[0usize, 26usize];
const FN_33_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_33_CALLEES: &[usize] = &[0usize, 34usize, 10usize, 166usize];
const FN_34_CALLEES: &[usize] = &[0usize, 31usize, 166usize];
const FN_35_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_35_CALLEES: &[usize] = &[0usize, 5usize, 166usize];
const FN_36_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_36_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_37_CALLEES: &[usize] = &[0usize, 31usize, 166usize];
const FN_38_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_38_CALLEES: &[usize] = &[0usize, 6usize, 35usize, 166usize];
const FN_39_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_39_CALLEES: &[usize] = &[0usize, 166usize, 32usize];
const FN_40_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_40_CALLEES: &[usize] = &[0usize, 166usize, 33usize];
const FN_41_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_41_CALLEES: &[usize] = &[0usize, 10usize, 36usize, 166usize];
const FN_42_GLOBALS: &[usize] = &[9usize];
const FN_42_CALLEES: &[usize] = &[0usize, 8usize, 166usize];
const FN_43_GLOBALS: &[usize] = &[9usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_44_GLOBALS: &[usize] = &[9usize];
const FN_44_CALLEES: &[usize] = &[0usize, 9usize, 166usize];
const FN_45_GLOBALS: &[usize] = &[9usize];
const FN_45_CALLEES: &[usize] = &[0usize, 166usize];
const FN_46_GLOBALS: &[usize] = &[9usize];
const FN_46_CALLEES: &[usize] = &[0usize, 10usize, 166usize];
const FN_47_GLOBALS: &[usize] = &[14usize, 1usize];
const FN_47_CALLEES: &[usize] = &[0usize, 153usize, 166usize, 13usize, 167usize, 0usize, 32usize, 2usize, 10usize, 36usize, 37usize, 156usize];
const FN_48_CALLEES: &[usize] = &[0usize];
const FN_49_CALLEES: &[usize] = &[0usize, 166usize];
const FN_50_CALLEES: &[usize] = &[0usize, 1usize, 155usize, 0usize, 166usize];
const FN_51_CALLEES: &[usize] = &[0usize, 0usize, 155usize, 1usize, 166usize];
const FN_52_CALLEES: &[usize] = &[0usize, 166usize];
const FN_53_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_54_CALLEES: &[usize] = &[0usize, 166usize];
const FN_55_CALLEES: &[usize] = &[0usize, 0usize, 155usize];
const FN_56_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 155usize];
const FN_57_GLOBALS: &[usize] = &[14usize];
const FN_57_CALLEES: &[usize] = &[0usize, 21usize, 24usize, 36usize];
const FN_58_CALLEES: &[usize] = &[0usize, 60usize];
const FN_59_CALLEES: &[usize] = &[0usize, 166usize];
const FN_60_CALLEES: &[usize] = &[0usize, 166usize];
const FN_61_CALLEES: &[usize] = &[0usize, 166usize];
const FN_62_CALLEES: &[usize] = &[0usize, 166usize];
const FN_63_CALLEES: &[usize] = &[0usize, 68usize];
const FN_64_GLOBALS: &[usize] = &[19usize, 16usize, 17usize];
const FN_64_CALLEES: &[usize] = &[0usize, 157usize];
const FN_65_GLOBALS: &[usize] = &[19usize];
const FN_65_CALLEES: &[usize] = &[0usize, 157usize, 12usize, 6usize, 35usize, 21usize, 1usize, 12usize];
const FN_66_GLOBALS: &[usize] = &[16usize];
const FN_66_CALLEES: &[usize] = &[0usize, 157usize];
const FN_67_CALLEES: &[usize] = &[0usize, 70usize];
const FN_68_CALLEES: &[usize] = &[0usize, 24usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 24usize, 2usize];
const FN_70_CALLEES: &[usize] = &[0usize, 61usize];
const FN_71_CALLEES: &[usize] = &[0usize, 157usize];
const FN_72_CALLEES: &[usize] = &[0usize, 166usize];
const FN_73_CALLEES: &[usize] = &[0usize, 2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 166usize];
const FN_75_CALLEES: &[usize] = &[0usize, 166usize];
const FN_76_CALLEES: &[usize] = &[0usize, 166usize];
const FN_77_CALLEES: &[usize] = &[0usize, 166usize];
const FN_78_CALLEES: &[usize] = &[0usize, 51usize];
const FN_79_CALLEES: &[usize] = &[0usize, 51usize];
const FN_80_CALLEES: &[usize] = &[0usize, 166usize];
const FN_81_CALLEES: &[usize] = &[0usize];
const FN_82_CALLEES: &[usize] = &[0usize, 51usize];
const FN_83_CALLEES: &[usize] = &[0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 62usize];
const FN_85_CALLEES: &[usize] = &[0usize, 63usize];
const FN_86_CALLEES: &[usize] = &[0usize, 157usize];
const FN_87_CALLEES: &[usize] = &[0usize, 26usize];
const FN_88_CALLEES: &[usize] = &[0usize, 24usize, 5usize];
const FN_89_CALLEES: &[usize] = &[0usize, 43usize, 67usize];
const FN_90_CALLEES: &[usize] = &[0usize, 64usize];
const FN_91_CALLEES: &[usize] = &[0usize, 65usize];
const FN_92_CALLEES: &[usize] = &[0usize, 66usize];
const FN_93_CALLEES: &[usize] = &[0usize, 1usize];
const FN_94_CALLEES: &[usize] = &[0usize, 67usize];
const FN_95_GLOBALS: &[usize] = &[19usize, 9usize];
const FN_95_CALLEES: &[usize] = &[0usize, 42usize, 68usize, 166usize];
const FN_96_GLOBALS: &[usize] = &[19usize, 1usize, 16usize, 17usize, 9usize];
const FN_96_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 12usize, 31usize, 20usize, 21usize, 33usize];
const FN_97_GLOBALS: &[usize] = &[19usize, 9usize];
const FN_97_CALLEES: &[usize] = &[0usize, 20usize, 166usize];
const FN_98_CALLEES: &[usize] = &[0usize, 67usize, 21usize, 166usize, 68usize, 70usize];
const FN_99_GLOBALS: &[usize] = &[19usize, 9usize];
const FN_99_CALLEES: &[usize] = &[0usize, 44usize, 69usize, 166usize];
const FN_100_GLOBALS: &[usize] = &[16usize, 19usize, 9usize];
const FN_100_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 33usize];
const FN_101_GLOBALS: &[usize] = &[19usize, 9usize];
const FN_101_CALLEES: &[usize] = &[0usize, 166usize, 24usize, 32usize, 20usize];
const FN_102_GLOBALS: &[usize] = &[19usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 155usize, 1usize, 2usize];
const FN_103_GLOBALS: &[usize] = &[19usize, 9usize];
const FN_103_CALLEES: &[usize] = &[0usize, 45usize, 70usize, 166usize];
const FN_104_GLOBALS: &[usize] = &[9usize];
const FN_104_CALLEES: &[usize] = &[0usize, 28usize, 166usize, 11usize];
const FN_105_GLOBALS: &[usize] = &[9usize];
const FN_105_CALLEES: &[usize] = &[0usize, 166usize];
const FN_106_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_106_CALLEES: &[usize] = &[0usize, 21usize, 166usize, 24usize];
const FN_107_GLOBALS: &[usize] = &[9usize];
const FN_107_CALLEES: &[usize] = &[0usize, 9usize, 166usize];
const FN_108_GLOBALS: &[usize] = &[9usize];
const FN_108_CALLEES: &[usize] = &[0usize, 166usize];
const FN_109_GLOBALS: &[usize] = &[9usize];
const FN_109_CALLEES: &[usize] = &[0usize, 10usize, 166usize];
const FN_110_GLOBALS: &[usize] = &[19usize, 1usize, 16usize, 17usize];
const FN_110_CALLEES: &[usize] = &[0usize, 157usize, 166usize, 12usize, 31usize, 20usize, 21usize, 33usize];
const FN_111_CALLEES: &[usize] = &[0usize, 24usize, 34usize, 20usize];
const FN_112_CALLEES: &[usize] = &[0usize, 24usize, 35usize, 20usize];
const FN_113_GLOBALS: &[usize] = &[19usize];
const FN_113_CALLEES: &[usize] = &[0usize, 70usize];
const FN_114_CALLEES: &[usize] = &[0usize, 24usize, 36usize, 20usize];
const FN_115_CALLEES: &[usize] = &[0usize, 166usize];
const FN_116_GLOBALS: &[usize] = &[22usize];
const FN_116_CALLEES: &[usize] = &[0usize, 96usize, 85usize, 95usize, 97usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_CALLEES: &[usize] = &[0usize, 41usize];
const FN_119_CALLEES: &[usize] = &[0usize];
const FN_120_CALLEES: &[usize] = &[0usize];
const FN_121_CALLEES: &[usize] = &[0usize];
const FN_122_CALLEES: &[usize] = &[0usize, 95usize, 168usize];
const FN_123_CALLEES: &[usize] = &[0usize, 92usize];
const FN_124_CALLEES: &[usize] = &[0usize, 158usize];
const FN_125_GLOBALS: &[usize] = &[22usize];
const FN_125_CALLEES: &[usize] = &[0usize, 9usize, 0usize, 166usize];
const FN_126_GLOBALS: &[usize] = &[22usize];
const FN_126_CALLEES: &[usize] = &[0usize, 166usize];
const FN_127_CALLEES: &[usize] = &[0usize, 36usize];
const FN_128_CALLEES: &[usize] = &[0usize, 9usize, 0usize, 166usize, 85usize];
const FN_129_CALLEES: &[usize] = &[0usize, 12usize, 38usize, 21usize, 85usize];
const FN_130_CALLEES: &[usize] = &[0usize, 4usize, 85usize, 0usize];
const FN_131_CALLEES: &[usize] = &[0usize, 5usize];
const FN_132_CALLEES: &[usize] = &[0usize, 100usize, 85usize];
const FN_133_CALLEES: &[usize] = &[0usize, 76usize];
const FN_134_CALLEES: &[usize] = &[0usize, 76usize];
const FN_135_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 1usize, 9usize, 0usize, 0usize, 1usize, 169usize, 85usize];
const FN_136_CALLEES: &[usize] = &[0usize];
const FN_137_CALLEES: &[usize] = &[0usize, 76usize];
const FN_138_CALLEES: &[usize] = &[0usize, 76usize];
const FN_139_GLOBALS: &[usize] = &[22usize];
const FN_139_CALLEES: &[usize] = &[0usize, 50usize, 166usize];
const FN_140_CALLEES: &[usize] = &[0usize, 93usize];
const FN_141_CALLEES: &[usize] = &[0usize, 98usize, 85usize];
const FN_142_CALLEES: &[usize] = &[0usize, 158usize];
const FN_143_GLOBALS: &[usize] = &[22usize];
const FN_143_CALLEES: &[usize] = &[0usize, 41usize, 166usize];
const FN_144_CALLEES: &[usize] = &[0usize, 94usize];
const FN_145_CALLEES: &[usize] = &[0usize, 42usize, 71usize];
const FN_146_CALLEES: &[usize] = &[0usize, 94usize];
const FN_147_GLOBALS: &[usize] = &[22usize, 1usize];
const FN_147_CALLEES: &[usize] = &[0usize, 41usize, 166usize, 100usize, 85usize];
const FN_148_CALLEES: &[usize] = &[0usize, 94usize, 34usize, 71usize, 166usize];
const FN_149_GLOBALS: &[usize] = &[19usize, 9usize, 16usize];
const FN_149_CALLEES: &[usize] = &[0usize, 51usize, 166usize, 1usize, 153usize, 25usize, 26usize];
const FN_150_GLOBALS: &[usize] = &[9usize];
const FN_150_CALLEES: &[usize] = &[0usize, 43usize, 166usize, 27usize];
const FN_151_GLOBALS: &[usize] = &[9usize];
const FN_151_CALLEES: &[usize] = &[0usize, 43usize, 166usize, 28usize];
const FN_152_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_152_CALLEES: &[usize] = &[0usize, 166usize, 51usize];
const FN_153_GLOBALS: &[usize] = &[9usize];
const FN_153_CALLEES: &[usize] = &[0usize, 46usize, 166usize, 9usize];
const FN_154_GLOBALS: &[usize] = &[9usize];
const FN_154_CALLEES: &[usize] = &[0usize, 46usize, 166usize, 10usize];
const FN_155_GLOBALS: &[usize] = &[9usize];
const FN_155_CALLEES: &[usize] = &[0usize, 46usize, 166usize, 11usize];
const FN_156_GLOBALS: &[usize] = &[22usize, 1usize];
const FN_156_CALLEES: &[usize] = &[0usize, 41usize, 166usize, 100usize, 85usize];
const FN_157_CALLEES: &[usize] = &[0usize, 2usize, 23usize, 9usize];
const FN_158_GLOBALS: &[usize] = &[14usize];
const FN_158_CALLEES: &[usize] = &[0usize, 166usize, 23usize, 1usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_160_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 9usize, 1usize, 0usize, 169usize];
const FN_161_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 9usize, 1usize, 169usize, 50usize];
const FN_162_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 24usize, 23usize, 22usize, 0usize, 9usize, 0usize, 0usize, 169usize, 50usize];
const FN_163_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 23usize];
const FN_164_CALLEES: &[usize] = &[0usize, 95usize, 166usize, 23usize, 24usize, 2usize, 1usize, 9usize, 0usize, 169usize, 50usize, 1usize, 155usize, 0usize, 0usize, 160usize, 22usize, 161usize, 99usize];
const FN_165_CALLEES: &[usize] = &[0usize, 58usize];
const FN_166_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_167_GLOBALS: &[usize] = &[23usize];
const FN_167_CALLEES: &[usize] = &[0usize, 56usize, 2usize, 9usize];
const FN_168_CALLEES: &[usize] = &[0usize, 166usize];
const FN_169_CALLEES: &[usize] = &[0usize];
const FN_170_CALLEES: &[usize] = &[0usize];
const FN_171_CALLEES: &[usize] = &[0usize, 166usize];
const FN_172_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 57usize, 2usize, 9usize];
const FN_174_CALLEES: &[usize] = &[0usize, 1usize];
const FN_175_CALLEES: &[usize] = &[0usize, 166usize];
const FN_176_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 162usize, 166usize, 2usize, 163usize, 164usize, 165usize, 1usize, 0usize, 169usize];
const FN_177_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 25usize, 162usize, 1usize, 166usize, 165usize, 167usize, 0usize, 32usize, 2usize, 168usize, 154usize, 13usize, 55usize, 1usize];
const FN_178_GLOBALS: &[usize] = &[14usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 10usize, 166usize, 32usize, 0usize, 2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 10usize, 3usize, 0usize, 0usize, 169usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 169usize];
const FN_181_CALLEES: &[usize] = &[0usize, 59usize];
const FN_182_CALLEES: &[usize] = &[0usize, 60usize, 1usize, 155usize, 154usize, 1usize];
const FN_183_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 26usize, 59usize, 1usize];
const FN_184_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 166usize, 1usize, 5usize, 63usize, 7usize, 169usize, 155usize, 170usize, 169usize, 167usize, 3usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 166usize, 26usize, 59usize, 13usize, 169usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 166usize, 7usize, 1usize, 169usize, 10usize, 3usize];
const FN_187_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 26usize, 59usize, 56usize, 54usize, 7usize, 169usize, 155usize, 170usize, 3usize];
const FN_188_CALLEES: &[usize] = &[0usize, 26usize, 66usize, 1usize];
const FN_189_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize, 58usize, 166usize];
const FN_191_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 58usize, 2usize, 6usize, 4usize, 25usize, 167usize, 154usize, 169usize, 2usize, 169usize];
const FN_192_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 58usize, 2usize, 59usize, 169usize];
const FN_194_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 58usize, 2usize, 25usize, 61usize, 59usize, 56usize, 169usize];
const FN_195_CALLEES: &[usize] = &[0usize, 67usize, 58usize, 166usize];
const FN_196_GLOBALS: &[usize] = &[14usize];
const FN_196_CALLEES: &[usize] = &[0usize, 153usize, 58usize, 53usize, 166usize, 13usize, 2usize, 12usize, 9usize, 154usize, 1usize, 33usize, 2usize, 22usize, 169usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_198_CALLEES: &[usize] = &[0usize, 166usize, 10usize, 170usize, 171usize, 7usize, 25usize, 5usize, 0usize, 169usize];
const FN_199_CALLEES: &[usize] = &[0usize, 10usize, 3usize, 168usize, 0usize, 155usize, 154usize, 60usize, 1usize, 33usize, 170usize, 169usize];
const FN_200_CALLEES: &[usize] = &[0usize, 25usize, 162usize, 166usize, 165usize, 167usize];
const FN_201_CALLEES: &[usize] = &[0usize, 55usize];
const FN_202_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 26usize, 2usize, 1usize, 169usize, 2usize, 11usize, 172usize];
const FN_203_CALLEES: &[usize] = &[0usize, 166usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 169usize];
const FN_204_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 3usize];
const FN_205_CALLEES: &[usize] = &[0usize, 11usize, 166usize];
const FN_206_CALLEES: &[usize] = &[0usize, 60usize];
const FN_207_CALLEES: &[usize] = &[0usize, 26usize, 59usize, 1usize, 1usize, 8usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize, 79usize, 13usize, 2usize, 1usize, 2usize, 169usize, 1usize, 11usize, 174usize, 166usize];
const FN_210_CALLEES: &[usize] = &[0usize, 104usize];
const FN_211_CALLEES: &[usize] = &[0usize, 171usize];
const FN_212_GLOBALS: &[usize] = &[3usize];
const FN_212_CALLEES: &[usize] = &[0usize, 64usize, 171usize, 62usize, 166usize, 77usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 2usize, 58usize, 2usize, 11usize, 4usize, 169usize];
const FN_214_GLOBALS: &[usize] = &[3usize];
const FN_214_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 166usize, 2usize, 2usize, 11usize, 4usize, 169usize];
const FN_215_CALLEES: &[usize] = &[0usize, 59usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 1usize, 26usize, 59usize];
const FN_217_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 59usize, 1usize, 11usize, 2usize, 8usize, 166usize, 169usize];
const FN_218_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 169usize];
const FN_219_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 26usize, 59usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 12usize, 9usize, 36usize];
const FN_221_CALLEES: &[usize] = &[0usize, 80usize, 166usize];
const FN_222_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 34usize, 71usize];
const FN_223_CALLEES: &[usize] = &[0usize, 46usize, 71usize, 166usize];
const FN_224_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 24usize, 71usize];
const FN_225_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 71usize];
const FN_226_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 12usize];
const FN_227_CALLEES: &[usize] = &[0usize, 80usize, 166usize];
const FN_228_CALLEES: &[usize] = &[0usize, 80usize, 166usize];
const FN_229_CALLEES: &[usize] = &[0usize, 80usize, 166usize];
const FN_230_CALLEES: &[usize] = &[0usize];
const FN_231_CALLEES: &[usize] = &[0usize, 166usize];
const FN_232_CALLEES: &[usize] = &[0usize];
const FN_233_CALLEES: &[usize] = &[0usize, 62usize, 166usize];
const FN_234_CALLEES: &[usize] = &[0usize, 64usize];
const FN_235_CALLEES: &[usize] = &[0usize, 80usize, 166usize, 101usize, 175usize, 3usize, 100usize, 76usize];
const FN_236_CALLEES: &[usize] = &[0usize, 73usize, 102usize];
const FN_237_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 100usize, 175usize, 76usize];
const FN_238_CALLEES: &[usize] = &[0usize, 73usize, 103usize];
const FN_239_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 72usize, 13usize, 11usize, 36usize, 27usize, 24usize];
const FN_240_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 72usize, 10usize, 12usize, 36usize, 9usize, 0usize, 9usize];
const FN_241_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 166usize, 2usize, 169usize];
const FN_242_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 71usize, 13usize, 11usize, 26usize, 34usize, 2usize, 25usize, 169usize, 99usize];
const FN_243_CALLEES: &[usize] = &[0usize, 166usize, 71usize, 13usize, 3usize, 2usize, 169usize, 99usize];
const FN_244_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 72usize, 153usize, 9usize, 11usize, 9usize];
const FN_245_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 72usize, 153usize, 9usize, 11usize, 24usize, 71usize, 10usize, 3usize];
const FN_246_CALLEES: &[usize] = &[0usize];
const FN_247_CALLEES: &[usize] = &[0usize];
const FN_248_CALLEES: &[usize] = &[0usize];
const FN_249_CALLEES: &[usize] = &[0usize];
const FN_250_CALLEES: &[usize] = &[0usize];
const FN_251_CALLEES: &[usize] = &[0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 111usize, 13usize, 4usize, 2usize, 169usize];
const FN_253_CALLEES: &[usize] = &[0usize, 163usize, 164usize, 166usize];
const FN_254_CALLEES: &[usize] = &[0usize, 1usize, 163usize, 164usize, 166usize];
const FN_255_CALLEES: &[usize] = &[0usize, 112usize];
const FN_256_CALLEES: &[usize] = &[0usize, 1usize, 165usize];
const FN_257_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 2usize, 169usize];
const FN_258_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 166usize, 11usize, 11usize, 3usize, 169usize];
const FN_259_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
const FN_260_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_261_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 2usize, 169usize];
const FN_262_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 10usize, 7usize, 3usize, 111usize, 5usize, 169usize, 36usize];
const FN_263_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 7usize, 11usize, 26usize, 11usize, 3usize, 25usize, 169usize, 1usize];
const FN_264_GLOBALS: &[usize] = &[31usize, 30usize];
const FN_264_CALLEES: &[usize] = &[0usize, 72usize, 10usize, 12usize];
const FN_265_CALLEES: &[usize] = &[0usize, 72usize, 0usize];
const FN_266_GLOBALS: &[usize] = &[24usize];
const FN_266_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 72usize, 114usize];
const FN_267_GLOBALS: &[usize] = &[31usize, 30usize];
const FN_267_CALLEES: &[usize] = &[0usize, 10usize, 12usize];
const FN_268_CALLEES: &[usize] = &[0usize, 173usize];
const FN_269_CALLEES: &[usize] = &[0usize, 153usize];
const FN_270_CALLEES: &[usize] = &[0usize, 0usize];
const FN_271_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 116usize];
const FN_272_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 116usize, 13usize, 4usize, 2usize, 169usize, 1usize];
const FN_273_CALLEES: &[usize] = &[0usize, 25usize, 166usize];
const FN_274_CALLEES: &[usize] = &[0usize, 13usize, 85usize, 2usize, 169usize];
const FN_275_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 166usize, 2usize, 173usize, 169usize];
const FN_276_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 166usize, 2usize, 169usize];
const FN_277_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 173usize, 7usize, 72usize, 11usize, 13usize, 11usize, 3usize, 169usize];
const FN_278_CALLEES: &[usize] = &[0usize, 166usize, 116usize];
const FN_279_CALLEES: &[usize] = &[0usize, 59usize];
const FN_280_CALLEES: &[usize] = &[0usize, 9usize, 104usize];
const FN_281_CALLEES: &[usize] = &[0usize, 9usize, 105usize];
const FN_282_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_283_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_284_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_285_GLOBALS: &[usize] = &[24usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize, 106usize];
const FN_286_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_287_CALLEES: &[usize] = &[0usize, 10usize, 166usize, 176usize];
const FN_288_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_289_GLOBALS: &[usize] = &[24usize, 29usize];
const FN_289_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 72usize, 10usize];
const FN_290_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_291_CALLEES: &[usize] = &[0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 107usize];
const FN_293_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 166usize, 11usize, 11usize, 3usize, 169usize, 1usize, 166usize, 10usize, 112usize, 110usize];
const FN_294_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 170usize, 116usize, 72usize, 114usize];
const FN_295_GLOBALS: &[usize] = &[24usize];
const FN_295_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 2usize, 0usize, 108usize, 54usize, 107usize];
const FN_296_GLOBALS: &[usize] = &[24usize];
const FN_296_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 116usize, 170usize, 54usize, 13usize, 2usize, 169usize];
const FN_297_CALLEES: &[usize] = &[0usize, 166usize, 170usize, 116usize, 0usize, 173usize, 3usize, 13usize, 2usize, 169usize];
const FN_298_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize];
const FN_299_CALLEES: &[usize] = &[0usize, 59usize, 166usize, 0usize, 173usize];
const FN_300_CALLEES: &[usize] = &[0usize, 2usize, 11usize, 166usize];
const FN_301_GLOBALS: &[usize] = &[24usize];
const FN_301_CALLEES: &[usize] = &[0usize, 59usize];
const FN_302_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 59usize];
const FN_303_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 131usize];
const FN_304_CALLEES: &[usize] = &[0usize, 7usize, 72usize, 141usize, 3usize, 9usize, 142usize, 119usize, 169usize];
const FN_305_GLOBALS: &[usize] = &[34usize, 36usize, 35usize];
const FN_305_CALLEES: &[usize] = &[0usize, 11usize, 10usize, 12usize];
const FN_306_CALLEES: &[usize] = &[0usize, 170usize, 166usize];
const FN_307_CALLEES: &[usize] = &[0usize, 166usize, 160usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_309_CALLEES: &[usize] = &[0usize, 121usize, 144usize];
const FN_310_CALLEES: &[usize] = &[0usize, 74usize, 166usize, 176usize, 116usize, 10usize, 62usize, 170usize, 70usize];
const FN_311_GLOBALS: &[usize] = &[33usize];
const FN_311_CALLEES: &[usize] = &[0usize, 13usize, 72usize, 2usize, 166usize, 27usize, 71usize, 2usize, 116usize, 113usize, 3usize, 2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 72usize, 114usize, 3usize];
const FN_313_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 72usize, 13usize, 2usize, 27usize, 71usize, 2usize, 116usize, 113usize, 3usize, 2usize];
const FN_314_CALLEES: &[usize] = &[0usize, 166usize, 62usize, 116usize];
const FN_315_CALLEES: &[usize] = &[0usize, 165usize, 166usize, 62usize, 116usize];
const FN_316_GLOBALS: &[usize] = &[33usize];
const FN_316_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 2usize, 169usize];
const FN_317_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 9usize, 72usize, 114usize, 127usize, 166usize, 109usize, 112usize];
const FN_318_CALLEES: &[usize] = &[0usize, 5usize, 144usize];
const FN_319_CALLEES: &[usize] = &[0usize, 166usize, 101usize, 64usize, 7usize, 5usize, 169usize, 121usize];
const FN_320_CALLEES: &[usize] = &[0usize, 7usize, 144usize];
const FN_321_CALLEES: &[usize] = &[0usize, 129usize, 123usize, 166usize, 64usize, 5usize];
fn bound_adapter_322(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_322(vm, p0, p1, p2, host)
}

const FN_323_CALLEES: &[usize] = &[0usize, 148usize, 166usize, 0usize];
const FN_324_CALLEES: &[usize] = &[0usize, 166usize, 71usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 114usize, 128usize, 166usize, 166usize, 0usize, 173usize, 71usize, 1usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[34usize];
const FN_326_CALLEES: &[usize] = &[0usize, 72usize, 12usize, 166usize, 10usize, 146usize, 0usize, 114usize, 0usize, 136usize];
const FN_327_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_328_GLOBALS: &[usize] = &[36usize, 35usize];
const FN_328_CALLEES: &[usize] = &[0usize, 166usize, 12usize, 10usize, 153usize, 0usize];
const FN_329_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 2usize, 170usize, 173usize, 113usize, 72usize, 127usize, 166usize, 125usize, 13usize, 128usize, 59usize, 139usize, 112usize, 8usize];
const FN_330_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 71usize, 2usize, 169usize];
const FN_331_CALLEES: &[usize] = &[0usize, 128usize, 165usize, 166usize, 8usize];
const FN_332_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 71usize, 173usize, 169usize, 135usize, 0usize, 3usize, 116usize];
const FN_333_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 71usize, 173usize, 169usize, 64usize, 74usize, 176usize, 116usize, 10usize, 62usize, 170usize, 70usize];
const FN_334_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 2usize, 4usize, 169usize, 135usize, 0usize, 173usize, 170usize, 116usize, 72usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 11usize, 4usize, 169usize, 135usize, 0usize, 173usize, 116usize, 72usize, 170usize, 14usize];
const FN_336_CALLEES: &[usize] = &[0usize, 166usize, 135usize, 0usize, 173usize, 116usize, 72usize];
const FN_337_CALLEES: &[usize] = &[0usize, 166usize, 9usize, 72usize, 114usize, 127usize, 166usize, 118usize, 108usize];
const FN_338_CALLEES: &[usize] = &[0usize, 166usize, 71usize, 0usize, 72usize, 114usize, 127usize, 166usize, 118usize, 108usize];
const FN_339_CALLEES: &[usize] = &[0usize, 166usize, 9usize, 124usize, 72usize, 114usize, 128usize, 166usize, 135usize, 8usize, 138usize, 136usize, 0usize, 59usize];
const FN_340_CALLEES: &[usize] = &[0usize, 166usize, 12usize];
const FN_341_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 170usize, 116usize, 0usize, 173usize, 72usize, 13usize, 2usize, 13usize, 2usize, 11usize, 4usize, 169usize, 11usize, 147usize, 26usize, 11usize];
const FN_342_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 166usize, 173usize, 2usize, 169usize];
const FN_343_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_344_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 114usize];
const FN_345_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 13usize, 4usize, 2usize, 169usize, 1usize];
const FN_346_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 166usize, 64usize, 74usize, 176usize, 116usize, 62usize, 127usize, 0usize];
const FN_347_CALLEES: &[usize] = &[0usize, 72usize, 116usize, 166usize, 113usize, 9usize, 124usize, 114usize, 15usize, 166usize];
const FN_348_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 11usize];
fn bound_adapter_349(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_349(vm, p0, p1, p2, p3, p4, host)
}

const FN_350_GLOBALS: &[usize] = &[24usize, 27usize, 31usize];
const FN_350_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 105usize, 54usize, 104usize, 72usize, 114usize, 10usize, 13usize];
const FN_351_GLOBALS: &[usize] = &[24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 112usize, 166usize, 13usize, 0usize, 59usize, 2usize, 113usize, 72usize, 116usize, 8usize, 166usize, 13usize, 4usize, 169usize];
const FN_352_GLOBALS: &[usize] = &[24usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 54usize, 169usize];
const FN_353_CALLEES: &[usize] = &[0usize, 72usize, 116usize, 166usize, 128usize, 165usize, 0usize, 59usize, 139usize, 125usize, 123usize, 124usize, 113usize, 13usize, 166usize, 14usize];
const FN_354_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_355_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize];
const FN_356_GLOBALS: &[usize] = &[24usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize, 54usize, 59usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize];
fn bound_adapter_358(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_358(vm, p0, p1, p2, p3, p4, host)
}

const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 72usize, 153usize, 2usize, 169usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 9usize, 124usize, 72usize, 114usize, 127usize, 166usize, 0usize, 153usize, 2usize, 169usize];
const FN_361_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 130usize, 114usize, 113usize, 71usize, 0usize, 72usize, 127usize, 166usize, 0usize, 173usize, 124usize, 153usize, 2usize, 169usize];
const FN_362_CALLEES: &[usize] = &[0usize, 129usize, 166usize, 166usize, 165usize, 128usize, 62usize, 116usize, 129usize, 8usize, 138usize, 139usize, 137usize, 0usize, 173usize, 12usize];
const FN_363_CALLEES: &[usize] = &[0usize, 116usize, 166usize, 116usize, 133usize, 145usize, 165usize, 113usize, 15usize, 0usize];
fn bound_adapter_364(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_364(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_365_CALLEES: &[usize] = &[0usize, 71usize, 166usize, 9usize, 72usize, 114usize, 127usize, 166usize, 118usize, 143usize];
const FN_366_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 115usize, 4usize, 173usize, 169usize];
const FN_367_CALLEES: &[usize] = &[0usize, 153usize, 166usize, 18usize, 19usize, 158usize, 20usize];
const FN_368_GLOBALS: &[usize] = &[24usize];
const FN_368_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 28usize, 2usize, 59usize, 107usize, 29usize, 169usize, 9usize, 72usize, 114usize, 71usize, 0usize, 127usize, 166usize, 165usize, 139usize, 137usize, 0usize, 173usize, 4usize, 128usize, 27usize, 114usize];
const FN_369_CALLEES: &[usize] = &[0usize, 7usize, 3usize, 26usize, 166usize, 5usize, 169usize];
const FN_370_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 166usize, 10usize, 166usize, 2usize, 169usize];
const FN_371_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 13usize, 3usize, 7usize, 72usize, 11usize, 3usize, 169usize, 2usize];
const FN_372_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 162usize, 166usize, 26usize, 11usize, 71usize, 115usize, 101usize, 4usize, 169usize];
const FN_373_CALLEES: &[usize] = &[0usize, 13usize, 115usize, 166usize, 101usize, 130usize, 26usize, 2usize, 169usize, 4usize, 27usize, 153usize];
const FN_374_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 72usize];
const FN_375_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 17usize];
const FN_376_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 0usize, 4usize, 17usize];
const FN_377_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 0usize, 17usize, 153usize, 2usize, 3usize, 4usize, 169usize];
const FN_378_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 18usize, 3usize, 4usize];
const FN_379_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 0usize, 18usize, 3usize, 8usize, 4usize];
const FN_380_GLOBALS: &[usize] = &[24usize];
const FN_380_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 59usize, 2usize, 0usize, 108usize, 17usize, 2usize, 54usize, 107usize, 169usize];
const FN_381_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 18usize, 3usize, 4usize, 2usize, 0usize, 13usize, 11usize, 4usize, 169usize];
const FN_382_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 150usize, 13usize, 2usize, 4usize, 17usize, 7usize, 5usize, 6usize, 169usize];
const FN_383_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 166usize, 2usize, 169usize];
const FN_384_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 173usize, 1usize, 2usize, 16usize, 0usize, 11usize, 152usize, 19usize, 7usize, 116usize, 113usize, 6usize, 5usize];
const FN_385_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 13usize, 2usize, 11usize, 4usize, 169usize];
const FN_386_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 4usize, 4usize, 169usize];
const FN_387_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 162usize, 166usize, 13usize, 1usize, 169usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 150usize, 112usize, 27usize, 114usize, 2usize, 4usize, 169usize];
const FN_389_CALLEES: &[usize] = &[0usize, 150usize, 138usize, 166usize, 13usize, 30usize, 71usize, 0usize, 72usize, 114usize, 128usize, 166usize, 165usize, 0usize, 173usize, 10usize, 136usize, 59usize, 132usize, 5usize, 3usize, 4usize, 27usize, 116usize, 4usize, 2usize, 169usize, 1usize, 155usize, 109usize, 139usize];
const FN_390_CALLEES: &[usize] = &[0usize, 166usize, 9usize, 71usize, 0usize, 72usize, 114usize, 127usize, 166usize, 16usize];
const FN_391_CALLEES: &[usize] = &[0usize, 116usize];
const FN_392_CALLEES: &[usize] = &[0usize, 112usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 26usize, 4usize, 27usize, 4usize, 169usize, 1usize, 28usize, 14usize, 112usize, 111usize, 142usize, 29usize, 2usize, 0usize, 153usize];
const FN_394_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 118usize, 109usize, 117usize, 2usize, 169usize, 166usize];
const FN_395_CALLEES: &[usize] = &[0usize, 155usize, 13usize, 117usize, 154usize, 4usize, 169usize];
const FN_396_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 2usize, 0usize];
const FN_397_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 59usize, 2usize, 3usize, 108usize, 7usize, 5usize, 110usize, 169usize, 13usize, 2usize, 67usize, 4usize, 11usize, 69usize];
const FN_398_CALLEES: &[usize] = &[0usize, 117usize, 166usize, 71usize, 140usize, 150usize, 10usize, 166usize, 165usize, 136usize, 0usize, 59usize, 114usize, 128usize, 131usize, 5usize, 3usize, 13usize, 7usize, 5usize, 110usize, 169usize, 2usize];
const FN_399_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 118usize, 111usize, 109usize, 2usize, 117usize, 27usize, 151usize, 17usize, 6usize, 169usize];
const FN_400_CALLEES: &[usize] = &[0usize, 28usize, 14usize, 117usize, 26usize, 166usize, 141usize, 29usize, 2usize, 0usize, 4usize, 169usize];
const FN_401_CALLEES: &[usize] = &[0usize, 28usize, 14usize, 26usize, 166usize, 29usize, 2usize, 0usize, 4usize, 169usize];
const FN_402_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 4usize, 26usize, 166usize, 0usize, 4usize, 0usize, 28usize, 31usize, 2usize, 13usize, 29usize, 2usize, 169usize, 143usize];
const FN_403_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 28usize, 2usize, 166usize, 14usize, 0usize, 4usize, 26usize, 29usize, 169usize, 2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 157usize, 28usize, 13usize, 29usize, 166usize, 26usize, 14usize, 31usize, 2usize, 0usize, 169usize, 2usize, 109usize, 143usize];
const FN_405_CALLEES: &[usize] = &[0usize, 0usize, 118usize, 117usize, 116usize];
const FN_406_CALLEES: &[usize] = &[0usize, 0usize, 145usize, 13usize, 139usize, 144usize, 4usize, 166usize, 2usize, 169usize, 156usize, 28usize, 29usize, 26usize, 2usize, 4usize];
const FN_407_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 59usize, 16usize, 137usize, 166usize, 4usize, 6usize, 5usize];
const FN_408_CALLEES: &[usize] = &[0usize, 166usize, 166usize, 59usize, 159usize, 133usize, 170usize, 116usize, 149usize, 16usize, 137usize, 5usize, 7usize, 4usize];
const FN_409_CALLEES: &[usize] = &[0usize, 122usize, 166usize, 0usize, 13usize, 71usize, 130usize, 117usize, 118usize, 0usize, 72usize, 114usize, 128usize, 166usize, 165usize, 0usize, 59usize, 0usize, 147usize, 2usize, 169usize, 148usize, 160usize, 146usize];
const FN_410_CALLEES: &[usize] = &[0usize, 166usize, 122usize, 13usize, 14usize, 2usize, 0usize, 27usize, 153usize, 72usize, 169usize, 0usize, 147usize, 148usize, 160usize, 146usize, 166usize, 116usize, 4usize, 26usize];
const FN_411_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 72usize, 27usize, 153usize, 2usize, 71usize, 26usize, 114usize, 128usize, 166usize, 165usize, 0usize, 173usize, 169usize];
const FN_412_CALLEES: &[usize] = &[0usize, 166usize, 133usize, 166usize, 10usize];
const FN_413_CALLEES: &[usize] = &[0usize, 72usize, 166usize, 13usize, 11usize, 0usize, 114usize, 127usize, 166usize, 134usize, 9usize, 0usize, 173usize, 13usize];
const FN_414_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 9usize, 149usize];
const FN_415_CALLEES: &[usize] = &[0usize, 166usize, 71usize, 1usize];
const FN_416_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 13usize, 1usize, 169usize];
const FN_417_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 159usize, 9usize, 170usize, 116usize, 8usize, 0usize, 173usize, 131usize, 123usize];
const FN_418_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 159usize, 9usize, 170usize, 116usize, 8usize];
const FN_419_CALLEES: &[usize] = &[0usize, 117usize, 64usize, 13usize, 166usize, 2usize, 115usize, 4usize, 68usize, 169usize];
const FN_420_GLOBALS: &[usize] = &[29usize];
const FN_420_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 162usize, 170usize, 116usize, 1usize, 24usize, 59usize, 0usize, 4usize, 72usize, 13usize, 2usize, 152usize, 20usize, 0usize, 1usize, 0usize, 151usize, 1usize, 13usize, 21usize, 11usize, 169usize];
const FN_421_GLOBALS: &[usize] = &[29usize];
const FN_421_CALLEES: &[usize] = &[0usize, 166usize, 116usize, 10usize, 21usize, 159usize, 9usize, 8usize, 0usize, 161usize];
const FN_422_GLOBALS: &[usize] = &[24usize];
const FN_422_CALLEES: &[usize] = &[0usize, 59usize];
const FN_423_GLOBALS: &[usize] = &[29usize, 24usize];
const FN_423_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 72usize, 13usize, 54usize, 2usize];
const FN_424_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 114usize];
const FN_425_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 169usize];
const FN_426_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 59usize, 116usize, 170usize];
const FN_427_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 24usize, 170usize, 1usize, 13usize, 2usize, 13usize, 4usize, 2usize, 169usize];
fn bound_adapter_428(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_428(vm, p0, p1, p2, p3, p4, host)
}

const FN_429_GLOBALS: &[usize] = &[24usize];
const FN_429_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 21usize, 54usize, 12usize, 150usize, 170usize, 116usize];
fn bound_adapter_430(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_430(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_431_CALLEES: &[usize] = &[0usize, 12usize, 166usize, 2usize, 0usize, 24usize, 1usize, 13usize, 4usize, 2usize, 169usize, 11usize];
const FN_432_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 59usize, 12usize, 170usize, 116usize, 1usize, 13usize, 4usize, 2usize, 169usize];
const FN_433_CALLEES: &[usize] = &[0usize, 133usize, 166usize, 166usize, 0usize, 11usize, 4usize, 6usize];
const FN_434_CALLEES: &[usize] = &[0usize, 166usize, 24usize];
const FN_435_CALLEES: &[usize] = &[0usize, 166usize];
const FN_436_CALLEES: &[usize] = &[0usize, 166usize, 116usize, 1usize, 0usize, 59usize, 170usize];
const FN_437_CALLEES: &[usize] = &[0usize, 166usize, 24usize, 170usize, 116usize];
const FN_438_CALLEES: &[usize] = &[0usize, 92usize, 164usize, 90usize];
const FN_439_GLOBALS: &[usize] = &[25usize, 29usize];
const FN_439_CALLEES: &[usize] = &[0usize, 1usize, 126usize, 166usize, 134usize, 0usize, 173usize, 131usize, 123usize, 133usize, 145usize, 166usize, 122usize, 116usize, 147usize, 170usize, 119usize, 22usize, 10usize, 21usize, 159usize, 9usize, 8usize, 10usize, 23usize];
const FN_440_CALLEES: &[usize] = &[0usize, 93usize, 163usize, 94usize, 166usize];
const FN_441_CALLEES: &[usize] = &[166usize];
const FN_462_CALLEES: &[usize] = &[159usize];
const FN_464_CALLEES: &[usize] = &[166usize];
const FN_467_CALLEES: &[usize] = &[166usize];
const FN_471_CALLEES: &[usize] = &[166usize];
const FN_472_CALLEES: &[usize] = &[166usize];
const FN_475_CALLEES: &[usize] = &[166usize];
const FN_478_CALLEES: &[usize] = &[166usize];
const FN_485_CALLEES: &[usize] = &[166usize];
const FN_489_CALLEES: &[usize] = &[166usize];
const FN_490_CALLEES: &[usize] = &[166usize];
const FN_491_CALLEES: &[usize] = &[166usize];
const FN_493_CALLEES: &[usize] = &[166usize];
const FN_494_CALLEES: &[usize] = &[166usize];
const FN_495_CALLEES: &[usize] = &[173usize];
const FN_497_CALLEES: &[usize] = &[172usize];
const FN_498_CALLEES: &[usize] = &[166usize];
const FN_500_CALLEES: &[usize] = &[166usize];
const FN_504_CALLEES: &[usize] = &[166usize];
const FN_507_CALLEES: &[usize] = &[166usize];
const FN_508_CALLEES: &[usize] = &[166usize];
const FN_509_CALLEES: &[usize] = &[166usize];
const FN_511_CALLEES: &[usize] = &[166usize];
const FN_514_CALLEES: &[usize] = &[0usize, 166usize, 165usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dfecf3fe66af, globals: &[], callees: FN_335_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_db4c6f8bf6e7, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: bound_adapter_358, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_cbb59fb20a1a, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_a9d0464685d5, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_888748818ce1, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fb78714f20d, globals: &[], callees: FN_408_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_30f0ddf8ccef, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_186d1c0e26c0, globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_50e9ba939fbe, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0376aa1c1c74, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_3683a2f8d7e9, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e1fea392230b, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c59267b7a6aa, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_9bf83e8c7b7c, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5f0084b4ceaf, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_17de53d44a90, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ead8d71a7055, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c6220dba7040, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_364, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_8e66c501da8e, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7c29cabc1d68, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ba96dccaf47, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be76f48db77a, globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_ea9558319316, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b4a27025f49f, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_3649452f5136, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_51dd3c1c9f55, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_3649452f5136, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_0cdf8809564c, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: bound_adapter_322, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e8fc0c2f6c4c, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e9e8becfb495, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_20ed2f71bb81, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b1c0fec53e81, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_58bfa0877828, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c0296a3eb653, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c3c63bc3aa84, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_158805595e37, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2517c01a4683, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_73262c1265b2, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4888a81e5103, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a94e150f0ed3, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e7a41cbf4b02, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fde424840c21, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7186993646f4, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_1055035dd8c0, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_902d24f0bc42, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_349, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_428, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fb385db0669e, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_075c1277a47f, globals: &[], callees: FN_435_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c8ef7b3bf66b, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: bound_adapter_430, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e7be8c810ebd, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a6c61910f471, globals: &[], callees: FN_432_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_27aaa3cb9114, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f2340190950c, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ece3b1734d5, globals: &[], callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_803fb230173c, globals: &[], callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ed247cfa309, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a9acae168912, globals: &[], callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dcce91d2e133, globals: &[], callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e6ff4c83b62, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_6df8689f059b, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f9ce687d90ae, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30ec60d4302a, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7e58af41e27d, globals: &[], callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7e58af41e27d, globals: &[], callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ace0563243a6, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c69686cacf82, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1a5f3f7571e2, globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acb2a186ecef, globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acb2a186ecef, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5cfd1c966ee0, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c1a365c57784, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f15f52fd10ac, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b9ec3478b1be, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f5ab0dd84882, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a07d59a0459c, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_998c31a576d2, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_27aaa3cb9114, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f2340190950c, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ece3b1734d5, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8850b1df958, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_609b70a572c5, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f148b5f5c14f, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e23aae24b862, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e6ff4c83b62, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_6df8689f059b, globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f9ce687d90ae, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7ec8bf846782, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_293ae2a09ea3, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_28a9f52b5bce, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4cf93470be08, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1acc39445a44, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5230ac976967, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3c62ec56fda8, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f90a3e72a759, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f90a3e72a759, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f90a3e72a759, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_40871f360722, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f573e6f88cb, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_67329667d7fd, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f573e6f88cb, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f573e6f88cb, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ca8d871e077c, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e6ff4c83b62, globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3594571ef794, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e02bb7a5ce3b, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_868a5fcb144d, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_94c31aaa12fa, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c56c009f41de, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cfe54f4f1606, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_da603e0969cb, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0364226cb1e8, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194f062f76fc, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4a4ae773c3d4, globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1592393fe606, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_04c43103713a, globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_2af4fe9e7d26, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8a603a474721, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_08e07943209e, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_188a11564f14, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d3a85f461ba8, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a70135e4cf19, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b238ded6c3fe, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fbaa521b0850, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f008f64e784a, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_9b9e4d79c2a8, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_59a0410eeb26, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dcce91d2e133, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_1cfdac67b063, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a9d07fdbedd6, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_027e6ffc1a1a, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_17e4d117a9e2, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0f8beff50967, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c83374c783a1, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_027e6ffc1a1a, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f9611536c652, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0f8beff50967, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0f8beff50967, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_d86c679958c9, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_7a16f73439fd, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_96e619be102f, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8af17106adda, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3fb365f8d3d7, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5115d7f51194, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_693942cdcc00, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b732433177f0, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: crate::ChunkFns::f_6fd970fde795, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4b73f85df29c, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_426d859a938f, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2d42b20c8b6d, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ce6c067746b7, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_79fac7176254, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_467c28fe0b64, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_89fc6bb3da58, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_8fe24f841c8a, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a29a9c37dbd, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_92e33a06770e, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a5de646d9370, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_fd7bec7f0343, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_7eccae14747f, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_5608bc66d021, globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f96711f5d0ad, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_00ffc2a16896, globals: &[], callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_24ebf50f1ba1, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c144f3e8be87, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f9c88727993d, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6b052b116544, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_567c2527c953, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_7e9084dc9fc6, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_580a7922b5b6, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2966cc564236, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d48b2a414280, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2502a8af3ff6, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c4f4901b79c3, globals: &[], callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c6e97ee70046, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5015758bb709, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3948a84700b8, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_162b60a1a7e7, globals: &[], callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_11c79f5620b0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ea4faf22326d, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a43a5ae7b21f, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_2c680f88091b, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_140fb33a5afe, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_32917fc773d9, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_7d1f4d7fcad4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_fa57b0c2b6ab, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a74c85b451e0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3f75c31e0aa0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_aba70ab0b976, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ffb3b9e53e54, globals: &[], callees: FN_491_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_deffe42432b7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_497_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ec7fee50bb79, globals: &[], callees: FN_500_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5591fa286389, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3abc88984867, globals: &[], callees: FN_55_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c55926dd782d, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e79c4e116bfd, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_bc6c808270d1, globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8fa562cbc853, globals: &[], callees: FN_493_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c3c4818e5a41, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_86a5c067518d, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61521f04344c, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b953838600c1, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_6cb216adc685, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c7ad525e5a02, globals: &[], callees: FN_344_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a46dcb1ea662, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f2a85c4ee930, globals: &[], callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ea2a791c1e09, globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b6cf541461dc, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a4773ed743de, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6330d70d2baa, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fdf7a8c602a3, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_fdb2a8a65c1a, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_accfcbd09a78, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bd21a306594f, globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c47768631c90, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a322913b6a8f, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_9607d677c9db, globals: &[], callees: FN_490_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_494_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_31af32cb558c, globals: &[], callees: FN_200_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3b6f3fbbb4a3, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f0da2366c908, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7503dfb81265, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_deaf01e451f9, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ea9ae49cf4e8, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a73ab5eebd75, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b96282108807, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_419c292e1d24, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a996482bc1ef, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_806bebbe070b, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c1b45e6caaf4, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_bc690076b9b5, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6fcbee9f82a3, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_583fc004ab13, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d4b9e9163611, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_5ec036ffae9b, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1cb4444243c5, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_23f5b44f7af2, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_8cd652216c79, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fff6398d8994, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_dc6e5bdb37fc, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5f02441fff39, globals: &[], callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7006172bb45c, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_b72dd4508945, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_507_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bae3ae8abdb, globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_241fa345f31b, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_162c1688385e, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a3eb421629c7, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_853e96823915, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_90383cde56ba, globals: &[], callees: FN_509_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d111f94255c, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7eb29a59d915, globals: &[], callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fab6c7792bec, globals: &[], callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a45a26c14c17, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8f0ec661a804, globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3979fdeb44f5, globals: &[], callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_de050b4b81f1, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_327504b23599, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_703887b4ca0f, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_671a96cacef8, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1674ef8dccc, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e75c24ce5706, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7d101c2d913a, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d111f94255c, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c65ede4802f8, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e881702eb44, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a45a26c14c17, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8f0ec661a804, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0e5bb44a1e78, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0cbcbc1ef76e, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_9d92c7701c67, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_49de3a4260ff, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e32d590b954e, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_329f5ce01511, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dbe6bf1cc46b, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0fabceb05d99, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b6a8cfd6ecb8, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_671a96cacef8, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1674ef8dccc, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e75c24ce5706, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b828c3bb90f0, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_70644cf2f7cf, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7931de08c6d9, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_64d7099dbc77, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_358231fcf579, globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d421c25ba8cd, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_22fbbfe4115b, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e881702eb44, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f1d61f915b91, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f6699ee6758d, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_56b1ab258317, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8394947df8a, globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a01f25005cd0, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ac9ed96b8296, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8394947df8a, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a01f25005cd0, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3f199480863a, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4374122c356c, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_93af815d1803, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a1df693f599, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_428301bbe702, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_16b21026a7f2, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0e5bb44a1e78, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ffdee7c93cbe, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3eb654e927a1, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3927290801c7, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d89853f7c7c5, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_49de3a4260ff, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a45a26c14c17, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5e048dbe7c1f, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f26f1b9b1ce2, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a4b8b05c5fad, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_45817b7043dc, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fdb0906f56bb, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bdc4fb2aaab1, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_990600c4a836, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_34a49f345dca, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7f5611e3ec20, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_db0ffa8054bf, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4ace6e6fdc3c, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e95ccc3f0b3d, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_96af5b585aea, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_5e4fbe80a2d9, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e4afd653eea2, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_35040c6ad2ee, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_038735e9e9c7, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_50743e251c31, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a4564f09a357, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_975343290a87, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2e9ae6967fad, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fec92329e980, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_87a4332dcdea, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_d725ff05410f, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_3505cdd4951f, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_49eed9e9e18f, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_97d4a47a22ec, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_9b4a1c598462, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a2a7ff38a2b7, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_3115182d87f1, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e06c1569c94c, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_50dcb07f1190, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_158afcdc83e9, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e59a8e4dd5a8, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_453b12f8e241, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f6caa6e6fc2a, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6da45e6623e3, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_4ca954bae270, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e763c10843ac, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bf98b8c73ee9, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f8c1fa65c96f, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_46d8beeec159, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_9c0d878b1a6c, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_ef0263fa8fe1, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e35c1d781ec7, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fef4b833a275, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_d53d5875197a, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6d49a122165e, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_204464088c5a, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_048ae2039d19, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c4ca7680544, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a581846b7cf0, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a581846b7cf0, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a66cd199e45b, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_00c2f600667b, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_77f8c2da62ca, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_00fd7f6217c8, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_dd64d7da387f, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_e56b6c35b49b, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d75803818c3c, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_02bd3f85ecb6, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9c75929638da, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f376520b4b5c, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_00fd7f6217c8, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f932b5a2a932, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_775099ef6e8b, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_47d0a89ab3c3, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_94baac17cf0e, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61f6b3f860a1, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8b33d2e74bc1, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6cd454760e8f, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_05be71efd2df, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_86ff6bf3c3c2, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1a7948f6337b, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6434cc0b492a, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_df10f54c504f, globals: &[], callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e01c94fc6cab, globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aed09ff7e27e, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_905321142c9b, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_89d41f426fd7, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_da0ef5f250a2, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_6774602392dd, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2463e72cc539, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_94015b9fbf5a, globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_de80390622fc, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_b50766a42176, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_30d3ae4a1ba8, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_cb298d486027, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b3a95b9a25fa, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b56a3042fc4f, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_daea03bcd7bc, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8e63c9bed8d7, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_25c1d52bfbf5, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a41907e41763, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e3d4e644d6be, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_38535251f258, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5e1271fe89af, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3dd4bf2481ba, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c47bb8df9be0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_cbe0184bd9b5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1a71d29336df, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_8b3529200404, globals: &[], callees: FN_498_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cb1aa58541c6, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_6f07359304f0, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_c1c69edd038d, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_7b2b3771f8f7, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_4d009124fde0, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c239f066ccbc, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_79815729aec3, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_16e5e69025c5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_53b864d8a1de, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f0d844e740e3, globals: &[], callees: FN_401_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_470053343055, globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ce7a44b7f744, globals: &[], callees: FN_511_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2b59315b7818, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0de929be56dc, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a5a79dab7242, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3002f0cd1024, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d4ef5bbec94, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_16a5c648c247, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3002f0cd1024, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_956ac04c06f0, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a80be209ca01, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4ce1c3955399, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee190614c423, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_15ed6333638e, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a95199099e27, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_609444ff4048, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f36d2b83b7ff, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6e1bc397641, globals: &[], callees: FN_508_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_83f2cd4c9f77, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_ce4a4f4eaaf0, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6a8842e4b04, globals: &[], callees: FN_514_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c47a122e87cb, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_RET_I32,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x3c, 0x5b, 0x3d, 0x65, 0x6e, 0x27, 0xf8, 0x7a, 0x15, 0xe4, 0x25, 0xd3, 0x96, 0x95, 0x9e, 0x0b, 0x39, 0xda, 0x42, 0x8a, 0xdf, 0x72, 0x88, 0x07, 0x6c, 0x4f, 0x07, 0xf9, 0xa9, 0x72, 0x10, 0x91]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590015381",
    accounting_version: 2u32,
    wasm_sha256: [0x7a, 0x04, 0xe3, 0xe2, 0x32, 0x0e, 0xeb, 0xbc, 0xbc, 0x31, 0x94, 0x10, 0x3b, 0x13, 0x98, 0x98, 0x6d, 0xf7, 0xf0, 0x03, 0x9d, 0xbe, 0xc4, 0x5d, 0x37, 0x10, 0x68, 0xa7, 0x6a, 0x02, 0x69, 0x68],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 0i32;
    let g34: i32 = 0i32;
    let g35: i32 = 0i32;
    let g36: i32 = 0i32;
    let g37: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
    Box::new(SubstituteInstance { vm })
}

enum TailTarget_i32 {
    Func322(i32, i32, i32),
    Func349(i32, i32, i64, i32, i32),
    Func430(i32, i32, i64, i64, i32, i32),
}

enum TailStep_i32 {
    Done(i32),
    Tail(TailTarget_i32),
}

impl SubstituteInstance {
    #[inline(never)]
    fn tail_dispatch_i32(vm: &mut SubstituteVm, mut step_val: TailStep_i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        loop {
            match step_val {
                TailStep_i32::Done(res) => return Ok(res),
                TailStep_i32::Tail(target) => match target {
                    TailTarget_i32::Func322(p0, p1, p2) => step_val = SubstituteInstance::fn_322_step(vm, p0, p1, p2, host)?,
                    TailTarget_i32::Func349(p0, p1, p2, p3, p4) => step_val = SubstituteInstance::fn_349_step(vm, p0, p1, p2, p3, p4, host)?,
                    TailTarget_i32::Func430(p0, p1, p2, p3, p4, p5) => step_val = SubstituteInstance::fn_430_step(vm, p0, p1, p2, p3, p4, p5, host)?,
                },
            }
        }
    }

}

impl SubstituteInstance {
    #[inline(never)]
    fn fn_322_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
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
    let mut l64: i64 = 0i64;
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
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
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
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 112usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            l3 = s_i32_0;
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = l1;
            l5 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l4;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = l5;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            l7 = s_i32_0;
            s_i32_0 = l7;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l8 = s_i64_0;
    s_i64_0 = l8;
    s_i64_1 = 4096i64;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l9 = s_i64_0;
    s_i64_0 = l8;
    s_i64_1 = l9;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l10 = s_i32_0;
    s_i32_0 = l0;
    l11 = s_i32_0;
    s_i32_0 = 0i32;
    l12 = s_i32_0;
    s_i32_0 = 0i32;
    l13 = s_i32_0;
    s_i32_0 = 0i32;
    l14 = s_i32_0;
    s_i32_0 = 0i32;
    l15 = s_i32_0;
    s_i32_0 = 0i32;
    l16 = s_i32_0;
    s_i32_0 = 0i32;
    l17 = s_i32_0;
    s_i32_0 = 0i32;
    l18 = s_i32_0;
    s_i32_0 = vm.get_i32(24usize)?;
    l19 = s_i32_0;
    s_i32_0 = 0i32;
    l20 = s_i32_0;
    s_i64_0 = 0i64;
    l21 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l21;
            s_i64_1 = l8;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l1;
            s_i64_1 = l21;
            s_i64_2 = 1114112i64;
            l22 = s_i64_2;
            s_i64_2 = 0i64;
            l23 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_2 = __t3;
            l24 = s_i32_2;
            s_i32_2 = l24;
            s_i64_3 = l22;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l24;
            s_i64_3 = l23;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l24;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l25 = s_i32_0;
            s_i32_0 = l25;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l26 = s_i32_0;
            s_i32_0 = l26;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l26;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = l10;
                    s_i32_1 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l27 = s_i64_0;
                    s_i64_0 = l27;
                    s_i64_1 = l8;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l1;
                            s_i64_1 = l27;
                            s_i64_2 = 1114112i64;
                            l28 = s_i64_2;
                            s_i64_2 = 0i64;
                            l29 = s_i64_2;
                            s_i32_2 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_2 = __t6;
                            l30 = s_i32_2;
                            s_i32_2 = l30;
                            s_i64_3 = l28;
                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                            s_i32_2 = l30;
                            s_i64_3 = l29;
                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                            s_i32_2 = l30;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l31 = s_i32_0;
                            s_i32_0 = l10;
                            s_i32_1 = l31;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l31;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            l19 = s_i32_0;
                            s_i32_0 = 1i32;
                            l20 = s_i32_0;
                            s_i64_0 = l27;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l21 = s_i64_0;
                        } else {
                            s_i32_0 = l26;
                            l19 = s_i32_0;
                            s_i32_0 = 1i32;
                            l20 = s_i32_0;
                            s_i64_0 = l27;
                            l21 = s_i64_0;
                        }
                    }
                    s_i32_0 = l14;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l16 = s_i32_0;
                        } else {
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l12;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l14;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l17;
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l13;
                        } else {
                            s_i32_0 = l14;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 271i32;
                                } else {
                                    s_i32_0 = 261i32;
                                }
                            }
                        }
                    }
                    l32 = s_i32_0;
                    s_i32_0 = l26;
                    s_i32_1 = l32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l12 = s_i32_0;
                            s_i32_0 = 0i32;
                            l14 = s_i32_0;
                            s_i32_0 = 0i32;
                            l15 = s_i32_0;
                            s_i32_0 = 0i32;
                            l16 = s_i32_0;
                            s_i32_0 = 0i32;
                            l17 = s_i32_0;
                            s_i32_0 = 0i32;
                            l18 = s_i32_0;
                            s_i32_0 = l10;
                            s_i32_1 = l25;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l26;
                            l19 = s_i32_0;
                            s_i32_0 = 1i32;
                            l20 = s_i32_0;
                            s_i64_0 = l21;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l21 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    s_i32_0 = l12;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l14;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l18;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l26;
                            s_i32_1 = vm.get_i32(24usize)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l25;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 113usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t9 = __call_res?;
                                    s_i32_0 = __t9;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l17;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = l20;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = l19;
                                                            s_i32_1 = 616i32;
                                                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                            'blk_22: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = l19;
                                                                    s_i32_1 = 640i32;
                                                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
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
                    l33 = s_i32_0;
                    s_i32_0 = l33;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l14;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l15;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l16;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l34 = s_i32_0;
                            s_i32_0 = l11;
                            s_i32_1 = l25;
                            s_i32_2 = l2;
                            s_i32_3 = l32;
                            s_i32_4 = l34;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                            l35 = s_i32_0;
                            s_i32_0 = l35;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l11 = s_i32_0;
                            s_i32_0 = l35;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 2i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l35;
                                    l36 = s_i32_0;
                                    s_i32_0 = l36;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                            s_i32_0 = l35;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i32_0 = __t12;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l10;
                                    s_i32_1 = l35;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i32_0 = l14;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                            l16 = s_i32_0;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = vm.get_i32(24usize)?;
                                    l19 = s_i32_0;
                                    s_i32_0 = 1i32;
                                    l20 = s_i32_0;
                                    s_i64_0 = l21;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l21 = s_i64_0;
                                    continue 'blk_4;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = l10;
                    s_i32_1 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l14;
                    'blk_29: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l16 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = l26;
                    l19 = s_i32_0;
                    s_i32_0 = 1i32;
                    l20 = s_i32_0;
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l21 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l26;
            s_i32_1 = 246i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l26;
                    s_i32_1 = 247i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l12 = s_i32_0;
                    s_i32_0 = 248i32;
                    l13 = s_i32_0;
                    s_i32_0 = l10;
                    s_i32_1 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l26;
                    l19 = s_i32_0;
                    s_i32_0 = 1i32;
                    l20 = s_i32_0;
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l21 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l26;
            s_i32_1 = 249i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l26;
                    s_i32_1 = 250i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l12 = s_i32_0;
                    s_i32_0 = 251i32;
                    l13 = s_i32_0;
                    s_i32_0 = l10;
                    s_i32_1 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l26;
                    l19 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = 1i32;
                    l20 = s_i32_0;
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l21 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l26;
            s_i32_1 = 270i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = l10;
                    s_i32_1 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = 1i32;
                    l14 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = 0i32;
                    l15 = s_i32_0;
                    s_i32_0 = 0i32;
                    l16 = s_i32_0;
                    s_i32_0 = l1;
                    s_i64_1 = l21;
                    s_i64_2 = l8;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 3usize, s_i32_0, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l37 = s_i32_0;
                    s_i32_0 = l37;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l1;
                            l38 = s_i32_0;
                            s_i64_0 = l21;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l39 = s_i64_0;
                            s_i32_0 = l37;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l40 = s_i64_0;
                            s_i64_0 = l39;
                            s_i64_1 = l40;
                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l40;
                                    s_i32_1 = l38;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                    l41 = s_i32_0;
                                    s_i32_0 = l38;
                                    s_i64_1 = l39;
                                    s_i64_2 = l40;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t14 = __call_res?;
                                    s_i32_0 = __t14;
                                    l42 = s_i32_0;
                                    s_i32_0 = 8i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t15 = __call_res?;
                                    s_i32_0 = __t15;
                                    l43 = s_i32_0;
                                    s_i32_0 = l43;
                                    s_i32_1 = l41;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l43;
                                    s_i32_1 = l42;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l43;
                                } else {
                                    s_i32_0 = 0i32;
                                    l44 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t16 = __call_res?;
                                    s_i32_0 = __t16;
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
                                    s_i32_0 = 8i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t17 = __call_res?;
                                    s_i32_0 = __t17;
                                    l47 = s_i32_0;
                                    s_i32_0 = l47;
                                    s_i32_1 = l44;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l47;
                                    s_i32_1 = l46;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l47;
                                }
                            }
                            l48 = s_i32_0;
                            s_i32_0 = l48;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l48;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    l49 = s_i32_0;
                                    s_i32_0 = l10;
                                    s_i32_1 = l49;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                } else {
                                }
                            }
                            s_i32_0 = 1i32;
                            l15 = s_i32_0;
                            s_i32_0 = l37;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l19 = s_i32_0;
                            s_i32_0 = 1i32;
                            l20 = s_i32_0;
                            s_i32_0 = l37;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l21 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    s_i32_0 = l26;
                    l19 = s_i32_0;
                    s_i32_0 = 1i32;
                    l20 = s_i32_0;
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l21 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l26;
            s_i32_1 = 260i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i32_0 = l1;
                    vm.deduct_1(host)?;
                    s_i64_1 = l21;
                    s_i64_2 = 1i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    s_i64_2 = 1114112i64;
                    l50 = s_i64_2;
                    s_i64_2 = 0i64;
                    l51 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_2 = __t18;
                    l52 = s_i32_2;
                    s_i32_2 = l52;
                    s_i64_3 = l50;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l52;
                    s_i64_3 = l51;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l52;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l53 = s_i32_0;
                    s_i32_0 = l1;
                    s_i64_1 = l21;
                    s_i64_2 = 2i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    s_i64_2 = 1114112i64;
                    l54 = s_i64_2;
                    s_i64_2 = 0i64;
                    l55 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_2 = __t21;
                    l56 = s_i32_2;
                    s_i32_2 = l56;
                    s_i64_3 = l54;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l56;
                    s_i64_3 = l55;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l56;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l57 = s_i32_0;
                    s_i32_0 = l1;
                    s_i64_1 = l21;
                    s_i64_2 = 3i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    s_i64_2 = 1114112i64;
                    l58 = s_i64_2;
                    s_i64_2 = 0i64;
                    l59 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_2 = __t24;
                    l60 = s_i32_2;
                    s_i32_2 = l60;
                    s_i64_3 = l58;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l60;
                    s_i64_3 = l59;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l60;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t25 = __call_res?;
                    s_i32_0 = __t25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l61 = s_i32_0;
                    s_i32_0 = l10;
                    s_i32_1 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l53;
                    s_i32_1 = 262i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_40: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l57;
                            s_i32_1 = 280i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_41: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l17 = s_i32_0;
                            s_i32_0 = l53;
                            s_i32_1 = 640i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_42: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l53;
                                    s_i32_1 = 262i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_43: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l57;
                                            s_i32_1 = 640i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                            'blk_44: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = l57;
                                                    s_i32_1 = 310i32;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                    'blk_45: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = l61;
                                                            s_i32_1 = 640i32;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
                            l18 = s_i32_0;
                            s_i32_0 = l18;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l53;
                                    s_i32_1 = 262i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l1;
                                    s_i64_1 = l21;
                                    s_i64_2 = l8;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 4usize, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t27 = __call_res?;
                                    s_i32_0 = __t27;
                                    l62 = s_i32_0;
                                    s_i32_0 = l62;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                    'blk_48: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l1;
                                            l63 = s_i32_0;
                                            s_i64_0 = l21;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l64 = s_i64_0;
                                            s_i32_0 = l62;
                                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                                            l65 = s_i64_0;
                                            s_i64_0 = l64;
                                            s_i64_1 = l65;
                                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                            'blk_49: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = l65;
                                                    s_i32_1 = l63;
                                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                    l66 = s_i32_0;
                                                    s_i32_0 = l63;
                                                    s_i64_1 = l64;
                                                    s_i64_2 = l65;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, s_i64_2, host);
                                                    vm.exit_call();
                                                    let __t28 = __call_res?;
                                                    s_i32_0 = __t28;
                                                    l67 = s_i32_0;
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t29 = __call_res?;
                                                    s_i32_0 = __t29;
                                                    l68 = s_i32_0;
                                                    s_i32_0 = l68;
                                                    s_i32_1 = l66;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l68;
                                                    s_i32_1 = l67;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l68;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                    l69 = s_i32_0;
                                                    s_i32_0 = 16i32;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t30 = __call_res?;
                                                    s_i32_0 = __t30;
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
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t31 = __call_res?;
                                                    s_i32_0 = __t31;
                                                    l72 = s_i32_0;
                                                    s_i32_0 = l72;
                                                    s_i32_1 = l69;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l72;
                                                    s_i32_1 = l71;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l72;
                                                }
                                            }
                                            l73 = s_i32_0;
                                            s_i32_0 = l73;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = l73;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    l74 = s_i32_0;
                                                    s_i32_0 = l10;
                                                    s_i32_1 = l74;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                                    vm.exit_call();
                                                    __call_res?;
                                                } else {
                                                }
                                            }
                                            s_i32_0 = 263i32;
                                            l19 = s_i32_0;
                                            s_i32_0 = 1i32;
                                            l20 = s_i32_0;
                                            s_i32_0 = l62;
                                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                                            l21 = s_i64_0;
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
                    s_i32_0 = l26;
                    l19 = s_i32_0;
                    s_i32_0 = 1i32;
                    l20 = s_i32_0;
                    s_i64_0 = l21;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l21 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l26;
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_i32(24usize)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_52: {
                if s_i32_0 != 0 {
                    s_i32_0 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 113usize, s_i32_0, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_53: {
                if s_i32_0 != 0 {
                    s_i32_0 = l11;
                    s_i32_1 = l25;
                    s_i32_2 = l2;
                    s_i32_3 = l20;
                    s_i32_4 = l19;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    l75 = s_i32_0;
                    s_i32_0 = l75;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = l75;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 2i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_0 = __t34;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l75;
                            l76 = s_i32_0;
                            s_i32_0 = l76;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                        }
                    }
                    s_i32_0 = l75;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    'blk_55: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l10;
                            s_i32_1 = l75;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = vm.get_i32(24usize)?;
                            l19 = s_i32_0;
                            s_i32_0 = 1i32;
                            l20 = s_i32_0;
                            s_i64_0 = l21;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l21 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = l10;
            s_i32_1 = l25;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l26;
            l19 = s_i32_0;
            s_i32_0 = 1i32;
            l20 = s_i32_0;
            s_i64_0 = l21;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l21 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = l11;
    l77 = s_i32_0;
    s_i32_0 = 1i32;
    l78 = s_i32_0;
    s_i32_0 = l10;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 169usize, s_i32_0, host);
    vm.exit_call();
    let __t36 = __call_res?;
    s_i32_0 = __t36;
    l79 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t37 = __call_res?;
    s_i32_0 = __t37;
    l80 = s_i32_0;
    s_i32_0 = l80;
    s_i32_1 = l77;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l80;
    s_i32_1 = l78;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l80;
    s_i32_1 = l79;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l80;
    l81 = s_i32_0;
    s_i32_0 = l81;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_322(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_322_step(vm, p0, p1, p2, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_349_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    l5 = s_i32_0;
    s_i64_0 = l2;
    l6 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l7 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l8 = s_i64_0;
    s_i64_0 = 0i64;
    l9 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l9;
            s_i64_1 = l8;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l1;
            s_i64_1 = l9;
            s_i64_2 = 1114112i64;
            l10 = s_i64_2;
            s_i64_2 = 0i64;
            l11 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_2 = __t1;
            l12 = s_i32_2;
            s_i32_2 = l12;
            s_i64_3 = l10;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l12;
            s_i64_3 = l11;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l12;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l13 = s_i32_0;
            s_i32_0 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l14;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                    s_i32_1 = l13;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l15 = s_i64_0;
                    s_i64_0 = l15;
                    s_i64_1 = l8;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l7;
                            s_i32_1 = l1;
                            s_i64_2 = l15;
                            s_i64_3 = 1114112i64;
                            l16 = s_i64_3;
                            s_i64_3 = 0i64;
                            l17 = s_i64_3;
                            s_i32_3 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_3, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i32_3 = __t4;
                            l18 = s_i32_3;
                            s_i32_3 = l18;
                            s_i64_4 = l16;
                            ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
                            s_i32_3 = l18;
                            s_i64_4 = l17;
                            ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
                            s_i32_3 = l18;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_1, s_i64_2, s_i32_3, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i32_1 = __t5;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l15;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l9 = s_i64_0;
                        } else {
                            s_i64_0 = l15;
                            l9 = s_i64_0;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l14;
            s_i32_1 = 203i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l14;
                    s_i32_1 = 6i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l14;
                    s_i32_1 = 203i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
                        }
                    }
                    l19 = s_i32_0;
                    s_i32_0 = l7;
                    s_i32_1 = l13;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l9 = s_i64_0;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            s_i64_0 = l9;
                            s_i64_1 = l8;
                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            if s_i32_0 != 0 {
                                break 'blk_9;
                            }
                            s_i32_0 = l1;
                            s_i64_1 = l9;
                            s_i64_2 = 1114112i64;
                            l20 = s_i64_2;
                            s_i64_2 = 0i64;
                            l21 = s_i64_2;
                            s_i32_2 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_2 = __t6;
                            l22 = s_i32_2;
                            s_i32_2 = l22;
                            s_i64_3 = l20;
                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                            s_i32_2 = l22;
                            s_i64_3 = l21;
                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                            s_i32_2 = l22;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l23 = s_i32_0;
                            s_i32_0 = l7;
                            s_i32_1 = l23;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l9;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l9 = s_i64_0;
                            s_i32_0 = l23;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            s_i32_1 = l19;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_11: {
                                if s_i32_0 != 0 {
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
            s_i32_0 = l14;
            s_i32_1 = 270i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                    s_i32_1 = l13;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l9 = s_i64_0;
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            s_i64_0 = l9;
                            s_i64_1 = l8;
                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            if s_i32_0 != 0 {
                                break 'blk_13;
                            }
                            s_i32_0 = l1;
                            s_i64_1 = l9;
                            s_i64_2 = 1114112i64;
                            l24 = s_i64_2;
                            s_i64_2 = 0i64;
                            l25 = s_i64_2;
                            s_i32_2 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                            vm.exit_call();
                            let __t9 = __call_res?;
                            s_i32_2 = __t9;
                            l26 = s_i32_2;
                            s_i32_2 = l26;
                            s_i64_3 = l24;
                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                            s_i32_2 = l26;
                            s_i64_3 = l25;
                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                            s_i32_2 = l26;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                            l27 = s_i32_0;
                            s_i32_0 = l27;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            l28 = s_i32_0;
                            s_i32_0 = l28;
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l28;
                                    s_i32_1 = 2239i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l7;
                                    s_i32_1 = l27;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l9;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l29 = s_i64_0;
                                    s_i64_0 = l29;
                                    s_i64_1 = l8;
                                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l7;
                                            s_i32_1 = l1;
                                            s_i64_2 = l29;
                                            s_i64_3 = 1114112i64;
                                            l30 = s_i64_3;
                                            s_i64_3 = 0i64;
                                            l31 = s_i64_3;
                                            s_i32_3 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_3, host);
                                            vm.exit_call();
                                            let __t12 = __call_res?;
                                            s_i32_3 = __t12;
                                            l32 = s_i32_3;
                                            s_i32_3 = l32;
                                            s_i64_4 = l30;
                                            ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
                                            s_i32_3 = l32;
                                            s_i64_4 = l31;
                                            ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
                                            s_i32_3 = l32;
                                            vm.enter_call()?;
                                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_1, s_i64_2, s_i32_3, host);
                                            vm.exit_call();
                                            let __t13 = __call_res?;
                                            s_i32_1 = __t13;
                                            vm.enter_call()?;
                                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                                            vm.exit_call();
                                            __call_res?;
                                            s_i64_0 = l29;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l9 = s_i64_0;
                                        } else {
                                            s_i64_0 = l29;
                                            l9 = s_i64_0;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            s_i32_0 = l7;
                            s_i32_1 = l27;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l9;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l9 = s_i64_0;
                            s_i32_0 = l28;
                            s_i32_1 = 271i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_18: {
                                if s_i32_0 != 0 {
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
            s_i32_0 = l14;
            s_i32_1 = vm.get_i32(24usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 105usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l5;
                            s_i32_1 = l13;
                            s_i32_2 = l13;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 72usize, s_i32_2, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i32_2 = __t15;
                            s_i64_3 = l6;
                            s_i32_4 = l3;
                            s_i32_5 = l4;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                            vm.exit_call();
                            let __t16 = __call_res?;
                            s_i32_0 = __t16;
                            l33 = s_i32_0;
                            s_i32_0 = l33;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = l33;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 2i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t17 = __call_res?;
                            s_i32_0 = __t17;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l5;
                                    l34 = s_i32_0;
                                    s_i32_0 = 0i32;
                                    l35 = s_i32_0;
                                    s_i32_0 = l33;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t18 = __call_res?;
                                    s_i32_0 = __t18;
                                    l37 = s_i32_0;
                                    s_i32_0 = l37;
                                    s_i32_1 = l34;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l37;
                                    s_i32_1 = l35;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l37;
                                    s_i32_1 = l36;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l37;
                                    l38 = s_i32_0;
                                    s_i32_0 = l38;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                            s_i32_0 = l33;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t19 = __call_res?;
                            s_i32_0 = __t19;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l7;
                                    s_i32_1 = l33;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l9;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = l14;
                    s_i32_1 = 1927i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l14;
                            s_i32_1 = 260i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l6;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l6 = s_i64_0;
                        } else {
                            s_i32_0 = l14;
                            s_i32_1 = 1928i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l14;
                                    s_i32_1 = 261i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l6;
                                    s_i64_1 = 0i64;
                                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l6;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
                                    l6 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    s_i32_0 = l7;
                    s_i32_1 = l13;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 54usize, s_i32_0, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_0 = __t20;
            l39 = s_i32_0;
            s_i32_0 = l39;
            s_i32_1 = vm.get_i32(24usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = l39;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_0, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_0 = __t21;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_29: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l5;
                            s_i32_1 = l13;
                            s_i32_2 = l13;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 72usize, s_i32_2, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i32_2 = __t22;
                            s_i64_3 = l6;
                            s_i32_4 = l3;
                            s_i32_5 = l4;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                            vm.exit_call();
                            let __t23 = __call_res?;
                            s_i32_0 = __t23;
                            l40 = s_i32_0;
                            s_i32_0 = l40;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = l40;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 2i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t24 = __call_res?;
                            s_i32_0 = __t24;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l5;
                                    l41 = s_i32_0;
                                    s_i32_0 = 0i32;
                                    l42 = s_i32_0;
                                    s_i32_0 = l40;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t25 = __call_res?;
                                    s_i32_0 = __t25;
                                    l44 = s_i32_0;
                                    s_i32_0 = l44;
                                    s_i32_1 = l41;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    s_i32_1 = l42;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    s_i32_1 = l43;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    l45 = s_i32_0;
                                    s_i32_0 = l45;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                            s_i32_0 = l40;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t26 = __call_res?;
                            s_i32_0 = __t26;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l7;
                                    vm.deduct_1(host)?;
                                    s_i32_1 = l40;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l9;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = l7;
                    vm.deduct_1(host)?;
                    s_i32_1 = l13;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 72usize, s_i32_0, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            l46 = s_i32_0;
            s_i32_0 = l46;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 114usize, s_i32_0, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    s_i32_1 = l13;
                    s_i32_2 = l46;
                    s_i64_3 = l6;
                    s_i32_4 = l3;
                    s_i32_5 = l4;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                    vm.exit_call();
                    let __t29 = __call_res?;
                    s_i32_0 = __t29;
                    l47 = s_i32_0;
                    s_i32_0 = l47;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = l47;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_33: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l47;
                            l48 = s_i32_0;
                            s_i32_0 = l48;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                        }
                    }
                    s_i32_0 = l7;
                    s_i32_1 = l47;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l9;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l46;
            s_i32_1 = vm.get_i32(27usize)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 10usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = l46;
                    s_i32_1 = vm.get_i32(31usize)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    s_i32_1 = l13;
                    s_i32_2 = l46;
                    s_i64_3 = l6;
                    s_i32_4 = l3;
                    s_i32_5 = l4;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                    l49 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = l49;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = l49;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 2i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l5;
                            l50 = s_i32_0;
                            s_i32_0 = 0i32;
                            l51 = s_i32_0;
                            s_i32_0 = l49;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                            vm.exit_call();
                            let __t34 = __call_res?;
                            s_i32_0 = __t34;
                            l53 = s_i32_0;
                            s_i32_0 = l53;
                            s_i32_1 = l50;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l53;
                            s_i32_1 = l51;
                            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l53;
                            s_i32_1 = l52;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l53;
                            l54 = s_i32_0;
                            s_i32_0 = l54;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                        }
                    }
                    s_i32_0 = l49;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l7;
                            s_i32_1 = l49;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l9;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l9 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = l7;
            s_i32_1 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l9;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l5;
    l55 = s_i32_0;
    s_i32_0 = 1i32;
    l56 = s_i32_0;
    s_i32_0 = l7;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 169usize, s_i32_0, host);
    vm.exit_call();
    let __t36 = __call_res?;
    s_i32_0 = __t36;
    l57 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t37 = __call_res?;
    s_i32_0 = __t37;
    l58 = s_i32_0;
    s_i32_0 = l58;
    s_i32_1 = l55;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l58;
    s_i32_1 = l56;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l58;
    s_i32_1 = l57;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l58;
    l59 = s_i32_0;
    s_i32_0 = l59;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_349(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_349_step(vm, p0, p1, p2, p3, p4, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    fn fn_358(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 72usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l5 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 116usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l4;
                    s_i32_1 = 616i32;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l4;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 106usize, s_i32_0, host);
                            vm.exit_call();
                            let __t2 = __call_res?;
                            s_i32_0 = __t2;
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
    l6 = s_i32_0;
    s_i32_0 = l6;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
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
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l11;
            l12 = s_i32_0;
            s_i32_0 = l12;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_1 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 128usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l14 = s_i32_0;
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 165usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i32_0 = l15;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l16 = s_i32_0;
    s_i32_0 = l16;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 125usize, s_i32_0, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l16;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 123usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l16;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 124usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l16;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 130usize, s_i32_0, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                        }
                    }
                }
            }
        }
    }
    l17 = s_i32_0;
    s_i32_0 = l17;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l13;
            l18 = s_i32_0;
            s_i32_0 = 0i32;
            l19 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l20 = s_i32_0;
            s_i32_0 = l20;
            s_i32_1 = l20;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l20;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l20;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l20;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l20;
            l21 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l22 = s_i32_0;
            s_i32_0 = l22;
            s_i32_1 = l18;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = l19;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = l21;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l22;
            l23 = s_i32_0;
            s_i32_0 = l23;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l13;
    s_i32_1 = l16;
    s_i32_2 = l2;
    s_i32_3 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 113usize, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_2 = __t13;
    let __t14 = s_i32_0;
    let __t15 = s_i32_1;
    let __t16 = s_i32_2;
    return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func322(__t14, __t15, __t16)), host);
    }

    #[inline(never)]
    fn fn_364(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l4;
    s_i32_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 116usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            l6 = s_i32_0;
            s_i32_0 = 0i32;
            l7 = s_i32_0;
            s_i32_0 = 47i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l8;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 31i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 31i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i64_1 = 8675375877181372739i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l8;
            s_i64_1 = 2334956330750468464i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l8;
            s_i64_1 = 4708267568373264999i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l8;
            s_i32_1 = 83i32;
            ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 77i32;
            ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 32i32;
            ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 111i32;
            ops::i32_store8(vm, 0, s_i32_0, 44u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 100i32;
            ops::i32_store8(vm, 0, s_i32_0, 45u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 46u32, s_i32_1)?;
            s_i32_0 = l8;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l9 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l7;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = l9;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l10;
            l11 = s_i32_0;
            s_i32_0 = l11;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    l12 = s_i32_0;
    s_i32_0 = l12;
    s_i32_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 128usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = 2i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l12;
            l14 = s_i32_0;
            s_i32_0 = 0i32;
            l15 = s_i32_0;
            s_i32_0 = l13;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l17 = s_i32_0;
            s_i32_0 = l17;
            s_i32_1 = l14;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i32_1 = l15;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i32_1 = l16;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l17;
            l18 = s_i32_0;
            s_i32_0 = l18;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 165usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l12;
            l19 = s_i32_0;
            s_i32_0 = 0i32;
            l20 = s_i32_0;
            s_i32_0 = 54i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            l21 = s_i32_0;
            s_i32_0 = l21;
            s_i32_1 = l21;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 38i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 38i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i64_1 = 4708267568373264967i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l21;
            s_i64_1 = 2334382411613228371i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l21;
            s_i64_1 = 7598543892943762281i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l21;
            s_i64_1 = 7955925892589447022i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l21;
            s_i32_1 = 97i32;
            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 99i32;
            ops::i32_store8(vm, 0, s_i32_0, 49u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 116i32;
            ops::i32_store8(vm, 0, s_i32_0, 50u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 105i32;
            ops::i32_store8(vm, 0, s_i32_0, 51u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 118i32;
            ops::i32_store8(vm, 0, s_i32_0, 52u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 53u32, s_i32_1)?;
            s_i32_0 = l21;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l22 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l23 = s_i32_0;
            s_i32_0 = l23;
            s_i32_1 = l19;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l23;
            s_i32_1 = l20;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l23;
            s_i32_1 = l22;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l23;
            l24 = s_i32_0;
            s_i32_0 = l24;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = l25;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 3i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l25;
            s_i64_1 = 0i64;
            s_i64_2 = 1114112i64;
            l26 = s_i64_2;
            s_i64_2 = 0i64;
            l27 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_2 = __t11;
            l28 = s_i32_2;
            s_i32_2 = l28;
            s_i64_3 = l26;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l28;
            s_i64_3 = l27;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l28;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
            s_i32_1 = 586i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = l25;
                    s_i64_1 = 1i64;
                    s_i64_2 = 1114112i64;
                    l29 = s_i64_2;
                    s_i64_2 = 0i64;
                    l30 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_2 = __t14;
                    l31 = s_i32_2;
                    s_i32_2 = l31;
                    s_i64_3 = l29;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l31;
                    s_i64_3 = l30;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l31;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_0 = __t15;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    s_i32_1 = 615i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t17 = __call_res?;
    s_i32_0 = __t17;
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
    vm.deduct_1(host)?;
    l33 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 113usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    l35 = s_i32_0;
    s_i32_0 = l5;
    l36 = s_i32_0;
    s_i32_0 = l32;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 116usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    l37 = s_i32_0;
                    s_i32_0 = 0i32;
                    l38 = s_i32_0;
                    s_i32_0 = 44i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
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
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i64_1 = 8675375877181372739i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l39;
                    s_i64_1 = 2334956330750468464i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l39;
                    s_i64_1 = 4708267568373264999i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 83i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 77i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 32i32;
                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 31i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_1 = __t21;
                    l40 = s_i32_1;
                    s_i32_1 = l40;
                    s_i32_2 = l40;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 15i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 15i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i64_2 = 7526395108282430574i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 111i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 114i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 104i32;
                    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 97i32;
                    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
                    s_i32_1 = l40;
                    s_i32_2 = 100i32;
                    ops::i32_store8(vm, 0, s_i32_1, 30u32, s_i32_2)?;
                    s_i32_1 = l40;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l41 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_0 = __t24;
                    l42 = s_i32_0;
                    s_i32_0 = l42;
                    s_i32_1 = l37;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i32_1 = l38;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i32_1 = l41;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l42;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l5;
            s_i32_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 113usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l36 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 133usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 145usize, s_i32_0, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            l44 = s_i32_0;
            s_i32_0 = l44;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = l44;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 2i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    l45 = s_i32_0;
                    s_i32_0 = 0i32;
                    l46 = s_i32_0;
                    s_i32_0 = l44;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t29 = __call_res?;
                    s_i32_0 = __t29;
                    l48 = s_i32_0;
                    s_i32_0 = l48;
                    s_i32_1 = l45;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = l46;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = l47;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l48;
                    l49 = s_i32_0;
                    s_i32_0 = l49;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l44;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 165usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    l50 = s_i32_0;
                    s_i32_0 = 0i32;
                    l51 = s_i32_0;
                    s_i32_0 = 40i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                    l52 = s_i32_0;
                    s_i32_0 = l52;
                    s_i32_1 = l52;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 24i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 24i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i64_1 = 7954799949753971271i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l52;
                    s_i64_1 = 8314040875788560756i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l52;
                    s_i64_1 = 7598807740088020512i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 29i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_1 = __t32;
                    l53 = s_i32_1;
                    s_i32_1 = l53;
                    s_i32_2 = l53;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 13i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 13i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i64_2 = 2327608122520135030i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 100i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 99i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 111i32;
                    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 109i32;
                    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                    s_i32_1 = l53;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    s_i32_1 = 24i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_1 = __t34;
                    l54 = s_i32_1;
                    s_i32_1 = l54;
                    s_i32_2 = l54;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 8i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 8i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i64_2 = 7957695015293251440i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l54;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                    vm.exit_call();
                    let __t36 = __call_res?;
                    s_i32_0 = __t36;
                    l55 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t37 = __call_res?;
                    s_i32_0 = __t37;
                    vm.deduct_1(host)?;
                    l56 = s_i32_0;
                    s_i32_0 = l56;
                    s_i32_1 = l50;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l51;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l55;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l56;
                    l57 = s_i32_0;
                    s_i32_0 = l57;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l44;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l33 = s_i32_0;
        } else {
            s_i32_0 = l12;
            s_i32_1 = l25;
            s_i32_2 = l2;
            l58 = s_i32_2;
            s_i32_2 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_2 = __t38;
            l59 = s_i32_2;
            s_i32_2 = l59;
            s_i32_3 = l59;
            s_i32_4 = 16i32;
            s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
            ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
            s_i32_2 = l59;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
            s_i32_2 = l59;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
            s_i32_2 = l59;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
            s_i32_2 = l59;
            s_i32_3 = l58;
            ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
            s_i32_2 = l59;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 8usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l60 = s_i32_0;
            s_i32_0 = l60;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = l60;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 2i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t40 = __call_res?;
            s_i32_0 = __t40;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    l61 = s_i32_0;
                    s_i32_0 = 0i32;
                    l62 = s_i32_0;
                    s_i32_0 = l60;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t41 = __call_res?;
                    s_i32_0 = __t41;
                    l64 = s_i32_0;
                    s_i32_0 = l64;
                    s_i32_1 = l61;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l64;
                    s_i32_1 = l62;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l64;
                    s_i32_1 = l63;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l64;
                    l65 = s_i32_0;
                    s_i32_0 = l65;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l60;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l33 = s_i32_0;
        }
    }
    s_i32_0 = l33;
    s_i64_1 = l3;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 15usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t42 = __call_res?;
    s_i32_0 = __t42;
    l66 = s_i32_0;
    s_i32_0 = l12;
    s_i32_1 = l66;
    s_i64_2 = l3;
    s_i32_3 = l35;
    s_i32_4 = l36;
    let __t43 = s_i32_0;
    let __t44 = s_i32_1;
    let __t45 = s_i64_2;
    let __t46 = s_i32_3;
    let __t47 = s_i32_4;
    return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func349(__t43, __t44, __t45, __t46, __t47)), host);
    }

    #[inline(never)]
    fn fn_428(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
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
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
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
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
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
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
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
    let mut l119: i64 = 0i64;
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
    let mut l131: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    l5 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l6 = s_i64_0;
    s_i64_0 = l6;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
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
            s_i64_0 = l2;
            l11 = s_i64_0;
            s_i32_0 = 40i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l12;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 24i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 24i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i64_1 = 2334956331002456397i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l12;
            s_i64_1 = 8675375877332951414i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l12;
            s_i64_1 = 7957695011165139568i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l12;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l13 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l10;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i64_1 = l11;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l14;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i32_0 = l15;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l6;
    s_i64_2 = 1114112i64;
    l16 = s_i64_2;
    s_i64_2 = 0i64;
    l17 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_2 = __t5;
    l18 = s_i32_2;
    s_i32_2 = l18;
    s_i64_3 = l16;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l18;
    s_i64_3 = l17;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l18;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l19 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l6;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 21usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l20 = s_i32_0;
    s_i32_0 = l20;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l20;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l21 = s_i32_0;
            s_i32_0 = l1;
            l22 = s_i32_0;
            s_i64_0 = l6;
            l23 = s_i64_0;
            s_i32_0 = l21;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l24 = s_i64_0;
            s_i64_0 = l23;
            s_i64_1 = l24;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = l24;
                    s_i32_1 = l22;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l25 = s_i32_0;
                    s_i32_0 = l22;
                    s_i64_1 = l23;
                    s_i64_2 = l24;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_0 = __t8;
                    l26 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                    s_i32_1 = l25;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = l26;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l27;
                } else {
                    s_i32_0 = 0i32;
                    l28 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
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
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_0 = __t11;
                    l31 = s_i32_0;
                    s_i32_0 = l31;
                    s_i32_1 = l28;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l31;
                    s_i32_1 = l30;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            s_i32_0 = l32;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = l32;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = l5;
                    l34 = s_i32_0;
                    s_i32_0 = 1i32;
                    l35 = s_i32_0;
                    s_i32_0 = l33;
                    l36 = s_i32_0;
                    s_i32_0 = l21;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l37 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_1 = l38;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l38;
                    l39 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l40 = s_i32_0;
                    s_i32_0 = l40;
                    s_i32_1 = l34;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = l35;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = l36;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i64_1 = l37;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = l39;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l40;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                    return Ok(s_i32_0);
                } else {
                    s_i32_0 = l5;
                    l42 = s_i32_0;
                    s_i32_0 = 0i32;
                    l43 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l44 = s_i32_0;
                    s_i32_0 = l44;
                    s_i32_1 = l44;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l44;
                    l45 = s_i32_0;
                    s_i64_0 = l2;
                    l46 = s_i64_0;
                    s_i32_0 = 42i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_0 = __t15;
                    l47 = s_i32_0;
                    s_i32_0 = l47;
                    s_i32_1 = l47;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = 26i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = 26i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i64_1 = 2334106421097295433i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l47;
                    s_i64_1 = 8511913682519814758i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l47;
                    s_i64_1 = 7596573254445526113i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = 99i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l47;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    l48 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l49 = s_i32_0;
                    s_i32_0 = l49;
                    s_i32_1 = l42;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = l43;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = l45;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i64_1 = l46;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = l48;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l49;
                    l50 = s_i32_0;
                    s_i32_0 = l50;
                    return Ok(s_i32_0);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = l20;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 2i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = l20;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l51 = s_i32_0;
                    s_i32_0 = l5;
                    l52 = s_i32_0;
                    s_i32_0 = 0i32;
                    l53 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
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
                    s_i64_0 = l2;
                    l56 = s_i64_0;
                    s_i32_0 = l51;
                    l57 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    l58 = s_i32_0;
                    s_i32_0 = l58;
                    s_i32_1 = l52;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l58;
                    s_i32_1 = l53;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l58;
                    s_i32_1 = l55;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l58;
                    s_i64_1 = l56;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l58;
                    s_i32_1 = l57;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l58;
                    l59 = s_i32_0;
                    s_i32_0 = l59;
                    return Ok(s_i32_0);
                } else {
                }
            }
        }
    }
    s_i32_0 = l5;
    s_i32_1 = l19;
    vm.deduct_1(host)?;
    s_i64_2 = 1114652i64;
    l60 = s_i64_2;
    s_i64_2 = 0i64;
    l61 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_2 = __t20;
    l62 = s_i32_2;
    s_i32_2 = l62;
    s_i64_3 = l60;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l62;
    s_i64_3 = l61;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l62;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i32_0 = __t21;
    l63 = s_i32_0;
    s_i32_0 = l63;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l63;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l64 = s_i32_0;
            s_i32_0 = 0i32;
            l65 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_0 = __t22;
            l66 = s_i32_0;
            s_i32_0 = l66;
            s_i32_1 = l66;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l66;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l66;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l66;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l66;
            l67 = s_i32_0;
            s_i64_0 = l2;
            l68 = s_i64_0;
            s_i32_0 = l63;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l69 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            l70 = s_i32_0;
            s_i32_0 = l70;
            s_i32_1 = l64;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l70;
            s_i32_1 = l65;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l70;
            s_i32_1 = l67;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l70;
            s_i64_1 = l68;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l70;
            s_i32_1 = l69;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l70;
            l71 = s_i32_0;
            s_i32_0 = l71;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l63;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    l72 = s_i32_0;
    s_i32_0 = 0i32;
    l73 = s_i32_0;
    s_i32_0 = l72;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l19;
            s_i64_2 = 1114388i64;
            l74 = s_i64_2;
            s_i64_2 = 0i64;
            l75 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_2 = __t24;
            l76 = s_i32_2;
            s_i32_2 = l76;
            s_i64_3 = l74;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l76;
            s_i64_3 = l75;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l76;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l77 = s_i32_0;
            s_i32_0 = l77;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = l77;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    l78 = s_i32_0;
                    s_i32_0 = 0i32;
                    l79 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l80 = s_i32_0;
                    s_i32_0 = l80;
                    s_i32_1 = l80;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l80;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l80;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l80;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l80;
                    l81 = s_i32_0;
                    s_i64_0 = l2;
                    l82 = s_i64_0;
                    s_i32_0 = l77;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_0 = __t27;
                    l84 = s_i32_0;
                    s_i32_0 = l84;
                    s_i32_1 = l78;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l84;
                    s_i32_1 = l79;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l84;
                    s_i32_1 = l81;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l84;
                    s_i64_1 = l82;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l84;
                    s_i32_1 = l83;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l84;
                    l85 = s_i32_0;
                    s_i32_0 = l85;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l77;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
            l72 = s_i32_0;
            s_i32_0 = 1i32;
            l73 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l72;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l1;
            s_i64_2 = l2;
            s_i64_3 = l6;
            s_i32_4 = l73;
            s_i32_5 = l3;
            let __t28 = s_i32_0;
            let __t29 = s_i32_1;
            let __t30 = s_i64_2;
            let __t31 = s_i64_3;
            let __t32 = s_i32_4;
            let __t33 = s_i32_5;
            return DISPATCH.call_direct_p_i32_i32_i64_i64_i32_i32_ret_i32(vm, 0usize, __t28, __t29, __t30, __t31, __t32, __t33, host);
        } else {
        }
    }
    s_i32_0 = l5;
    s_i32_1 = l19;
    s_i64_2 = 1114509i64;
    l86 = s_i64_2;
    s_i64_2 = 0i64;
    l87 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_2 = __t34;
    l88 = s_i32_2;
    s_i32_2 = l88;
    s_i64_3 = l86;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l88;
    s_i64_3 = l87;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l88;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    l89 = s_i32_0;
    s_i32_0 = l89;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l89;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l90 = s_i32_0;
            s_i32_0 = 0i32;
            l91 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            l92 = s_i32_0;
            s_i32_0 = l92;
            s_i32_1 = l92;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l92;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l92;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l92;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l92;
            l93 = s_i32_0;
            s_i64_0 = l2;
            l94 = s_i64_0;
            s_i32_0 = l89;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l95 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_0 = __t37;
            l96 = s_i32_0;
            s_i32_0 = l96;
            s_i32_1 = l90;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l96;
            s_i32_1 = l91;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l96;
            s_i32_1 = l93;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l96;
            s_i64_1 = l94;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l96;
            s_i32_1 = l95;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l96;
            l97 = s_i32_0;
            s_i32_0 = l97;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l89;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    l98 = s_i32_0;
    s_i32_0 = l98;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l19;
            s_i64_2 = 1114673i64;
            l99 = s_i64_2;
            s_i64_2 = 0i64;
            vm.deduct_1(host)?;
            l100 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_2 = __t38;
            l101 = s_i32_2;
            s_i32_2 = l101;
            s_i64_3 = l99;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l101;
            s_i64_3 = l100;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l101;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l102 = s_i32_0;
            s_i32_0 = l102;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = l102;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    l103 = s_i32_0;
                    s_i32_0 = 0i32;
                    l104 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t40 = __call_res?;
                    s_i32_0 = __t40;
                    l105 = s_i32_0;
                    s_i32_0 = l105;
                    s_i32_1 = l105;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l105;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l105;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l105;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l105;
                    l106 = s_i32_0;
                    s_i64_0 = l2;
                    l107 = s_i64_0;
                    s_i32_0 = l102;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l108 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t41 = __call_res?;
                    s_i32_0 = __t41;
                    l109 = s_i32_0;
                    s_i32_0 = l109;
                    s_i32_1 = l103;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l109;
                    s_i32_1 = l104;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l109;
                    s_i32_1 = l106;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l109;
                    s_i64_1 = l107;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l109;
                    s_i32_1 = l108;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l109;
                    l110 = s_i32_0;
                    s_i32_0 = l110;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l102;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
            l98 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l98;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l1;
            s_i64_2 = l2;
            vm.deduct_1(host)?;
            s_i64_3 = l6;
            s_i32_4 = l3;
            s_i32_5 = l4;
            let __t42 = s_i32_0;
            let __t43 = s_i32_1;
            let __t44 = s_i64_2;
            let __t45 = s_i64_3;
            let __t46 = s_i32_4;
            let __t47 = s_i32_5;
            return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func430(__t42, __t43, __t44, __t45, __t46, __t47)), host);
        } else {
        }
    }
    s_i32_0 = l5;
    s_i32_1 = l19;
    s_i64_2 = 1114368i64;
    vm.deduct_1(host)?;
    l111 = s_i64_2;
    s_i64_2 = 0i64;
    l112 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
    vm.exit_call();
    let __t48 = __call_res?;
    s_i32_2 = __t48;
    l113 = s_i32_2;
    s_i32_2 = l113;
    s_i64_3 = l111;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l113;
    s_i64_3 = l112;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l113;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t49 = __call_res?;
    s_i32_0 = __t49;
    l114 = s_i32_0;
    s_i32_0 = l114;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l114;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l115 = s_i32_0;
            s_i32_0 = 0i32;
            l116 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            l117 = s_i32_0;
            s_i32_0 = l117;
            s_i32_1 = l117;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l117;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l117;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l117;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l117;
            l118 = s_i32_0;
            s_i64_0 = l2;
            l119 = s_i64_0;
            s_i32_0 = l114;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l120 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            l121 = s_i32_0;
            s_i32_0 = l121;
            s_i32_1 = l115;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l121;
            s_i32_1 = l116;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l121;
            s_i32_1 = l118;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l121;
            s_i64_1 = l119;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l121;
            s_i32_1 = l120;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l121;
            l122 = s_i32_0;
            s_i32_0 = l122;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l114;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l1;
            s_i64_2 = l6;
            s_i32_3 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i64_2, s_i32_3, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i32_0 = __t52;
            l123 = s_i32_0;
            s_i32_0 = l123;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = l123;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = l123;
                    l124 = s_i32_0;
                    s_i32_0 = l124;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l5;
            l125 = s_i32_0;
            s_i32_0 = 1i32;
            l126 = s_i32_0;
            s_i64_0 = 1114376i64;
            l127 = s_i64_0;
            s_i64_0 = 0i64;
            l128 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t53 = __call_res?;
            s_i32_0 = __t53;
            l129 = s_i32_0;
            s_i32_0 = l129;
            s_i64_1 = l127;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l129;
            s_i64_1 = l128;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l129;
            s_i32_1 = l123;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 101usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t54 = __call_res?;
            s_i32_0 = __t54;
            l130 = s_i32_0;
            s_i32_0 = l123;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 16u32)?;
            l131 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t55 = __call_res?;
            s_i32_0 = __t55;
            l132 = s_i32_0;
            s_i32_0 = l132;
            s_i32_1 = l132;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l132;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l132;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l132;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l132;
            l133 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t56 = __call_res?;
            s_i32_0 = __t56;
            l134 = s_i32_0;
            s_i32_0 = l134;
            s_i32_1 = l125;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l134;
            s_i32_1 = l126;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l134;
            s_i32_1 = l130;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l134;
            s_i64_1 = l131;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l134;
            s_i32_1 = l133;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l134;
            l135 = s_i32_0;
            s_i32_0 = l135;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l5;
    l136 = s_i32_0;
    s_i32_0 = 0i32;
    l137 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t57 = __call_res?;
    s_i32_0 = __t57;
    l138 = s_i32_0;
    s_i32_0 = l138;
    s_i32_1 = l138;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l138;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l138;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l138;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l138;
    l139 = s_i32_0;
    s_i64_0 = l2;
    l140 = s_i64_0;
    s_i32_0 = 59i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t58 = __call_res?;
    s_i32_0 = __t58;
    l141 = s_i32_0;
    s_i32_0 = l141;
    s_i32_1 = l141;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l141;
    s_i32_1 = 43i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l141;
    s_i32_1 = 43i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l141;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l141;
    s_i64_1 = 8245933071047814741i64;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l141;
    s_i64_1 = 8461244959899805044i64;
    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
    s_i32_0 = l141;
    s_i64_1 = 8315178114391285861i64;
    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
    s_i32_0 = l141;
    s_i64_1 = 2336920844664531315i64;
    ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
    s_i32_0 = l141;
    s_i64_1 = 7887319652481655620i64;
    ops::i64_store(vm, 0, s_i32_0, 48u32, s_i64_1)?;
    s_i32_0 = l141;
    s_i32_1 = 101i32;
    ops::i32_store8(vm, 0, s_i32_0, 56u32, s_i32_1)?;
    s_i32_0 = l141;
    s_i32_1 = 110i32;
    ops::i32_store8(vm, 0, s_i32_0, 57u32, s_i32_1)?;
    s_i32_0 = l141;
    s_i32_1 = 116i32;
    ops::i32_store8(vm, 0, s_i32_0, 58u32, s_i32_1)?;
    s_i32_0 = l141;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
    vm.exit_call();
    let __t59 = __call_res?;
    s_i32_0 = __t59;
    l142 = s_i32_0;
    s_i32_0 = 28i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t60 = __call_res?;
    s_i32_0 = __t60;
    l143 = s_i32_0;
    s_i32_0 = l143;
    s_i32_1 = l136;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l143;
    s_i32_1 = l137;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l143;
    s_i32_1 = l139;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l143;
    s_i64_1 = l140;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l143;
    s_i32_1 = l142;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l143;
    l144 = s_i32_0;
    s_i32_0 = l144;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    fn fn_430_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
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
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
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
    let mut l66: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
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
    let mut l101: i64 = 0i64;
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
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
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
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    l6 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l3;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l7 = s_i64_0;
    s_i64_0 = l7;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l1;
            s_i64_1 = l7;
            s_i64_2 = 1114112i64;
            l8 = s_i64_2;
            s_i64_2 = 0i64;
            l9 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_2 = __t1;
            l10 = s_i32_2;
            s_i32_2 = l10;
            s_i64_3 = l8;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l10;
            s_i64_3 = l9;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i32_1 = 310i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l11 = s_i32_0;
            s_i32_0 = 0i32;
            l12 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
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
            s_i64_0 = l2;
            l15 = s_i64_0;
            s_i32_0 = 48i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l16 = s_i32_0;
            s_i32_0 = l16;
            s_i32_1 = l16;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l16;
            s_i64_1 = 7954891196368708946i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l16;
            s_i64_1 = 8295751938406113652i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l16;
            s_i64_1 = 7599104626777945189i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l16;
            s_i64_1 = 7152877709699540338i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l16;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_1 = __t6;
            l17 = s_i32_1;
            s_i32_1 = l17;
            s_i32_2 = l17;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i64_2 = 7152892884083094304i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l17;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 51i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 49i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 49i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l17;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l17;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            s_i32_1 = 30i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_1 = __t8;
            l18 = s_i32_1;
            s_i32_1 = l18;
            s_i32_2 = l18;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 14i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 14i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i64_2 = 8007502892198620251i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l18;
            s_i32_2 = 112i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 101i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 114i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 97i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 110i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 100i32;
            ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
            s_i32_1 = l18;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l19 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l20 = s_i32_0;
            s_i32_0 = l20;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l20;
            s_i32_1 = l12;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l20;
            s_i32_1 = l14;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l20;
            s_i64_1 = l15;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l20;
            s_i32_1 = l19;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l20;
            l21 = s_i32_0;
            s_i32_0 = l21;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l7;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 21usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l22 = s_i32_0;
    s_i32_0 = l22;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l22;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l23 = s_i32_0;
            s_i32_0 = l23;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
        } else {
            s_i32_0 = l22;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l6;
                    l24 = s_i32_0;
                    s_i32_0 = 0i32;
                    l25 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                    s_i32_1 = l26;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l26;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l26;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l26;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l26;
                    l27 = s_i32_0;
                    s_i64_0 = l2;
                    l28 = s_i64_0;
                    s_i32_0 = 44i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l29 = s_i32_0;
                    s_i32_0 = l29;
                    s_i32_1 = l29;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i64_1 = 7308623593077498189i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l29;
                    s_i64_1 = 6734134239452405860i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l29;
                    s_i64_1 = 8246202458560162080i64;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 115i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                    s_i32_0 = l29;
                    s_i32_1 = 26i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_1 = __t15;
                    l30 = s_i32_1;
                    s_i32_1 = l30;
                    s_i32_2 = l30;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l30;
                    s_i32_2 = 10i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l30;
                    s_i32_2 = 10i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l30;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l30;
                    s_i64_2 = 8295751938406113652i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l30;
                    s_i32_2 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l30;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l30;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l31 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
                    l32 = s_i32_0;
                    s_i32_0 = l32;
                    s_i32_1 = l24;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l32;
                    s_i32_1 = l25;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l32;
                    s_i32_1 = l27;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l32;
                    s_i64_1 = l28;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l32;
                    s_i32_1 = l31;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l32;
                    l33 = s_i32_0;
                    s_i32_0 = l33;
                    return Ok(TailStep_i32::Done(s_i32_0));
                } else {
                    s_i32_0 = l22;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = l6;
                    l35 = s_i32_0;
                    s_i32_0 = 0i32;
                    l36 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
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
                    s_i64_0 = l2;
                    l39 = s_i64_0;
                    s_i32_0 = l34;
                    l40 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                    s_i32_1 = l35;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = l36;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = l38;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i64_1 = l39;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = l40;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l41;
                    l42 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = l42;
                    return Ok(TailStep_i32::Done(s_i32_0));
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l43 = s_i64_0;
    s_i64_0 = l43;
    s_i64_1 = 1i64;
    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
    l44 = s_i64_0;
    s_i32_0 = l1;
    s_i64_1 = l7;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i64_0 = __t21;
    l45 = s_i64_0;
    s_i64_0 = l45;
    s_i64_1 = l44;
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i64_1 = l45;
            s_i64_2 = 1114112i64;
            l46 = s_i64_2;
            s_i64_2 = 0i64;
            l47 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_2 = __t22;
            l48 = s_i32_2;
            s_i32_2 = l48;
            s_i64_3 = l46;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l48;
            s_i64_3 = l47;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l48;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            s_i32_1 = 6i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i64_1 = l45;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 21usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l49 = s_i32_0;
            s_i32_0 = l49;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 0i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l49;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l50 = s_i32_0;
                    s_i32_0 = l1;
                    s_i32_1 = l50;
                    vm.deduct_1(host)?;
                    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i64_0 = __t26;
                    l45 = s_i64_0;
                } else {
                    s_i32_0 = l49;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            s_i32_0 = l6;
                            l51 = s_i32_0;
                            s_i32_0 = 0i32;
                            l52 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                            vm.exit_call();
                            let __t27 = __call_res?;
                            s_i32_0 = __t27;
                            l53 = s_i32_0;
                            s_i32_0 = l53;
                            s_i32_1 = l53;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l53;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l53;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l53;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l53;
                            l54 = s_i32_0;
                            s_i64_0 = l2;
                            l55 = s_i64_0;
                            s_i32_0 = 44i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                            vm.exit_call();
                            let __t28 = __call_res?;
                            s_i32_0 = __t28;
                            l56 = s_i32_0;
                            s_i32_0 = l56;
                            s_i32_1 = l56;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 28i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 28i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i64_1 = 7308623593077498189i64;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l56;
                            s_i64_1 = 7526754601088589924i64;
                            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                            s_i32_0 = l56;
                            s_i64_1 = 8246202458560162080i64;
                            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 115i32;
                            ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 110i32;
                            ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                            s_i32_0 = l56;
                            s_i32_1 = 31i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
                            vm.exit_call();
                            let __t29 = __call_res?;
                            s_i32_1 = __t29;
                            l57 = s_i32_1;
                            s_i32_1 = l57;
                            s_i32_2 = l57;
                            s_i32_3 = 16i32;
                            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 15i32;
                            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 15i32;
                            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 1i32;
                            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i64_2 = 8295751938406113652i64;
                            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 116i32;
                            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 32i32;
                            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 108i32;
                            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 105i32;
                            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 115i32;
                            ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
                            s_i32_1 = l57;
                            s_i32_2 = 116i32;
                            ops::i32_store8(vm, 0, s_i32_1, 30u32, s_i32_2)?;
                            s_i32_1 = l57;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t30 = __call_res?;
                            s_i32_0 = __t30;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                            vm.exit_call();
                            let __t31 = __call_res?;
                            s_i32_0 = __t31;
                            l58 = s_i32_0;
                            s_i32_0 = 28i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                            vm.exit_call();
                            let __t32 = __call_res?;
                            s_i32_0 = __t32;
                            l59 = s_i32_0;
                            s_i32_0 = l59;
                            s_i32_1 = l51;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l59;
                            s_i32_1 = l52;
                            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l59;
                            s_i32_1 = l54;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l59;
                            s_i64_1 = l55;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l59;
                            s_i32_1 = l58;
                            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                            s_i32_0 = l59;
                            l60 = s_i32_0;
                            s_i32_0 = l60;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                            vm.deduct_1(host)?;
                            s_i32_0 = l49;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l61 = s_i32_0;
                            s_i32_0 = l6;
                            l62 = s_i32_0;
                            s_i32_0 = 0i32;
                            l63 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                            vm.exit_call();
                            let __t33 = __call_res?;
                            s_i32_0 = __t33;
                            l64 = s_i32_0;
                            s_i32_0 = l64;
                            s_i32_1 = l64;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l64;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l64;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l64;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l64;
                            l65 = s_i32_0;
                            s_i64_0 = l2;
                            l66 = s_i64_0;
                            s_i32_0 = l61;
                            l67 = s_i32_0;
                            s_i32_0 = 28i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                            vm.exit_call();
                            let __t34 = __call_res?;
                            s_i32_0 = __t34;
                            l68 = s_i32_0;
                            s_i32_0 = l68;
                            s_i32_1 = l62;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l68;
                            s_i32_1 = l63;
                            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l68;
                            s_i32_1 = l65;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l68;
                            s_i64_1 = l66;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l68;
                            s_i32_1 = l67;
                            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                            s_i32_0 = l68;
                            l69 = s_i32_0;
                            s_i32_0 = l69;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
        }
    }
    s_i64_0 = l45;
    s_i64_1 = l44;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l70 = s_i32_0;
            s_i32_0 = 0i32;
            l71 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i32_0 = __t35;
            l72 = s_i32_0;
            s_i32_0 = l72;
            s_i32_1 = l72;
            s_i32_2 = 16i32;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l72;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l72;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l72;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l72;
            l73 = s_i32_0;
            s_i64_0 = l2;
            l74 = s_i64_0;
            s_i32_0 = 52i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            l75 = s_i32_0;
            s_i32_0 = l75;
            s_i32_1 = l75;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 36i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 36i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i64_1 = 2334956331002456397i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l75;
            s_i64_1 = 2338615488418245733i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l75;
            s_i64_1 = 7575157263497262171i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l75;
            s_i64_1 = 8315178114073370734i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l75;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 49u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 116i32;
            ops::i32_store8(vm, 0, s_i32_0, 50u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 97i32;
            ops::i32_store8(vm, 0, s_i32_0, 51u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_1 = __t37;
            l76 = s_i32_1;
            s_i32_1 = l76;
            s_i32_2 = l76;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i64_2 = 8387236464176359796i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l76;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 108i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 105i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 115i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l76;
            s_i32_2 = 116i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l76;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_0 = __t38;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l77 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t40 = __call_res?;
            s_i32_0 = __t40;
            l78 = s_i32_0;
            s_i32_0 = l78;
            s_i32_1 = l70;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l78;
            s_i32_1 = l71;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l78;
            s_i32_1 = l73;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l78;
            s_i64_1 = l74;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l78;
            s_i32_1 = l77;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l78;
            l79 = s_i32_0;
            s_i32_0 = l79;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l45;
    s_i64_2 = 1114112i64;
    l80 = s_i64_2;
    s_i64_2 = 0i64;
    l81 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
    vm.exit_call();
    let __t41 = __call_res?;
    s_i32_2 = __t41;
    l82 = s_i32_2;
    s_i32_2 = l82;
    vm.deduct_1(host)?;
    s_i64_3 = l80;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l82;
    s_i64_3 = l81;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l82;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t42 = __call_res?;
    s_i32_0 = __t42;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
    vm.exit_call();
    let __t43 = __call_res?;
    s_i32_0 = __t43;
    s_i32_1 = 262i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_10: {
        if s_i32_0 != 0 {
            s_i64_0 = 1i64;
            l83 = s_i64_0;
            s_i64_0 = l45;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l45 = s_i64_0;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l45;
                    s_i64_1 = l44;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l83;
                            s_i64_1 = 0i64;
                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = l1;
                    s_i64_1 = l45;
                    s_i64_2 = 1114112i64;
                    l84 = s_i64_2;
                    s_i64_2 = 0i64;
                    l85 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
                    vm.exit_call();
                    let __t44 = __call_res?;
                    s_i32_2 = __t44;
                    l86 = s_i32_2;
                    s_i32_2 = l86;
                    s_i64_3 = l84;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l86;
                    s_i64_3 = l85;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l86;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t45 = __call_res?;
                    s_i32_0 = __t45;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_0 = __t46;
                    l87 = s_i32_0;
                    s_i32_0 = l87;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l45;
                            s_i64_1 = 2i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l45 = s_i64_0;
                        } else {
                            s_i32_0 = l87;
                            s_i32_1 = 262i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l83;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l83 = s_i64_0;
                                } else {
                                    s_i32_0 = l87;
                                    s_i32_1 = 263i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = l83;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
                                            l83 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                            s_i64_0 = l45;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l45 = s_i64_0;
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
            s_i64_0 = l45;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l45 = s_i64_0;
        }
    }
    s_i32_0 = 0i32;
    l88 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t47 = __call_res?;
    s_i32_0 = __t47;
    l90 = s_i32_0;
    s_i32_0 = l90;
    s_i32_1 = l90;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l90;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l90;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l90;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l90;
    l89 = s_i32_0;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l45;
            s_i64_1 = l44;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_17;
            }
            s_i32_0 = l1;
            s_i64_1 = l45;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t48 = __call_res?;
            s_i64_0 = __t48;
            l45 = s_i64_0;
            s_i64_0 = l45;
            s_i64_1 = l44;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_19: {
                if s_i32_0 != 0 {
                    break 'blk_17;
                } else {
                }
            }
            s_i32_0 = l1;
            s_i64_1 = l45;
            s_i64_2 = 1114112i64;
            l91 = s_i64_2;
            s_i64_2 = 0i64;
            l92 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_2, host);
            vm.exit_call();
            let __t49 = __call_res?;
            s_i32_2 = __t49;
            l93 = s_i32_2;
            s_i32_2 = l93;
            s_i64_3 = l91;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l93;
            s_i64_3 = l92;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l93;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            s_i32_1 = 312i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i64_0 = l45;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l45 = s_i64_0;
                    continue 'blk_18;
                } else {
                }
            }
            s_i32_0 = l6;
            s_i32_1 = l1;
            s_i64_2 = l45;
            s_i32_3 = l4;
            s_i32_4 = l5;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i64_2, s_i32_3, s_i32_4, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i32_0 = __t52;
            l94 = s_i32_0;
            s_i32_0 = l94;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = l94;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = l94;
                    l95 = s_i32_0;
                    s_i32_0 = l95;
                    return Ok(TailStep_i32::Done(s_i32_0));
                } else {
                }
            }
            s_i32_0 = l94;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 16u32)?;
            l45 = s_i64_0;
            s_i32_0 = l5;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l94;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 13usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t53 = __call_res?;
                    s_i32_0 = __t53;
                    l96 = s_i32_0;
                    s_i32_0 = l96;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = 0i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l96;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l97 = s_i32_0;
                            s_i32_0 = l97;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            s_i32_1 = l94;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l6;
                                    l98 = s_i32_0;
                                    s_i32_0 = 1i32;
                                    l99 = s_i32_0;
                                    s_i32_0 = l94;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l100 = s_i32_0;
                                    s_i64_0 = l43;
                                    l101 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t54 = __call_res?;
                                    s_i32_0 = __t54;
                                    l102 = s_i32_0;
                                    s_i32_0 = l102;
                                    s_i32_1 = l102;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l102;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l102;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l102;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l102;
                                    l103 = s_i32_0;
                                    s_i32_0 = 28i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t55 = __call_res?;
                                    s_i32_0 = __t55;
                                    l104 = s_i32_0;
                                    s_i32_0 = l104;
                                    s_i32_1 = l98;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l104;
                                    s_i32_1 = l99;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l104;
                                    s_i32_1 = l100;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l104;
                                    s_i64_1 = l101;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l104;
                                    s_i32_1 = l103;
                                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                                    s_i32_0 = l104;
                                    l105 = s_i32_0;
                                    s_i32_0 = l105;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = l96;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l106 = s_i32_0;
                        }
                    }
                } else {
                    s_i32_0 = l6;
                    l107 = s_i32_0;
                    s_i32_0 = 1i32;
                    l108 = s_i32_0;
                    s_i32_0 = l94;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l109 = s_i32_0;
                    s_i64_0 = l43;
                    l110 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t56 = __call_res?;
                    s_i32_0 = __t56;
                    l111 = s_i32_0;
                    s_i32_0 = l111;
                    s_i32_1 = l111;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l111;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l111;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l111;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l111;
                    l112 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
                    vm.exit_call();
                    let __t57 = __call_res?;
                    s_i32_0 = __t57;
                    l113 = s_i32_0;
                    s_i32_0 = l113;
                    s_i32_1 = l107;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l113;
                    s_i32_1 = l108;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l113;
                    s_i32_1 = l109;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l113;
                    s_i64_1 = l110;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l113;
                    s_i32_1 = l112;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l113;
                    l114 = s_i32_0;
                    s_i32_0 = l114;
                    return Ok(TailStep_i32::Done(s_i32_0));
                }
            }
            s_i32_0 = l88;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l88 = s_i32_0;
                    s_i32_0 = l94;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l89 = s_i32_0;
                } else {
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = l5;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = l88;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l115 = s_i32_0;
            s_i32_0 = 1i32;
            l116 = s_i32_0;
            s_i32_0 = l89;
            l117 = s_i32_0;
            s_i64_0 = l43;
            l118 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t58 = __call_res?;
            s_i32_0 = __t58;
            l119 = s_i32_0;
            s_i32_0 = l119;
            s_i32_1 = l119;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l119;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l119;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l119;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l119;
            l120 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
            vm.exit_call();
            let __t59 = __call_res?;
            s_i32_0 = __t59;
            l121 = s_i32_0;
            s_i32_0 = l121;
            s_i32_1 = l115;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l121;
            s_i32_1 = l116;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l121;
            s_i32_1 = l117;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l121;
            s_i64_1 = l118;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l121;
            s_i32_1 = l120;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l121;
            l122 = s_i32_0;
            s_i32_0 = l122;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l6;
    l123 = s_i32_0;
    s_i32_0 = 0i32;
    l124 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t60 = __call_res?;
    s_i32_0 = __t60;
    l125 = s_i32_0;
    s_i32_0 = l125;
    s_i32_1 = l125;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l125;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l125;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l125;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l125;
    l126 = s_i32_0;
    s_i64_0 = l2;
    l127 = s_i64_0;
    s_i32_0 = 60i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t61 = __call_res?;
    s_i32_0 = __t61;
    l128 = s_i32_0;
    s_i32_0 = l128;
    s_i32_1 = l128;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 44i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 44i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i64_1 = 7521983764430352206i64;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l128;
    s_i64_1 = 8246202458559704681i64;
    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
    s_i32_0 = l128;
    s_i64_1 = 7598805623977112421i64;
    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
    s_i32_0 = l128;
    s_i64_1 = 7236850772546186863i64;
    ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
    s_i32_0 = l128;
    s_i64_1 = 3684053639442098464i64;
    ops::i64_store(vm, 0, s_i32_0, 48u32, s_i64_1)?;
    s_i32_0 = l128;
    s_i32_1 = 57i32;
    ops::i32_store8(vm, 0, s_i32_0, 56u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 55i32;
    ops::i32_store8(vm, 0, s_i32_0, 57u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 32i32;
    ops::i32_store8(vm, 0, s_i32_0, 58u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 111i32;
    ops::i32_store8(vm, 0, s_i32_0, 59u32, s_i32_1)?;
    s_i32_0 = l128;
    s_i32_1 = 29i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_1, host);
    vm.exit_call();
    let __t62 = __call_res?;
    s_i32_1 = __t62;
    l129 = s_i32_1;
    s_i32_1 = l129;
    s_i32_2 = l129;
    s_i32_3 = 16i32;
    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 13i32;
    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 13i32;
    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 1i32;
    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i64_2 = 3546080169821479026i64;
    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
    s_i32_1 = l129;
    s_i32_2 = 32i32;
    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 108i32;
    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 105i32;
    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 115i32;
    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
    s_i32_1 = l129;
    s_i32_2 = 116i32;
    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
    s_i32_1 = l129;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t63 = __call_res?;
    s_i32_0 = __t63;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
    vm.exit_call();
    let __t64 = __call_res?;
    s_i32_0 = __t64;
    l130 = s_i32_0;
    s_i32_0 = 28i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 166usize, s_i32_0, host);
    vm.exit_call();
    let __t65 = __call_res?;
    s_i32_0 = __t65;
    l131 = s_i32_0;
    s_i32_0 = l131;
    s_i32_1 = l123;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l131;
    s_i32_1 = l124;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l131;
    s_i32_1 = l126;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l131;
    s_i64_1 = l127;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l131;
    s_i32_1 = l130;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l131;
    l132 = s_i32_0;
    s_i32_0 = l132;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_430(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_430_step(vm, p0, p1, p2, p3, p4, p5, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__c_32" => self.vm.globals_i32.get(33usize).copied(),
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

